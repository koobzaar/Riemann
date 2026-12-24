//! The next item from one analysis to the next: what moves it, what does not, and what the player
//! wants instead.

use std::sync::Mutex;

use super::*;
use crate::{
    api::Reason,
    view::{Main, Note, Strip, Track},
};

const ROD_OF_AGES: u32 = 6657;
const RABADON: u32 = 3089;
const VOID_STAFF: u32 = 3135;

/// The shop as the backend ranks it: item, score, chance of beating the next, and how much of the
/// score is against this enemy team.
type Ranking = Vec<(&'static str, f64, f64, f64)>;

/// A player with Rod of Ages, and a backend that ranks the rest as told.
struct Shopping {
    h: Harness,
    ranking: Arc<Mutex<Ranking>>,
    readings: usize,
    /// The last view drawn.
    view: View,
}

impl Shopping {
    fn new(ranking: Ranking) -> Self {
        let ranking = Arc::new(Mutex::new(ranking));
        let told = Arc::clone(&ranking);
        let mut h = Harness::with(Arc::new(Rewritten::items(Box::new(move |request| {
            (request.item_pool == ItemPool::Shop).then(|| Ok(ranked(&told.lock().expect("unpoisoned"))))
        }))));
        h.send(holding(&[ROD_OF_AGES], 748.0, true));
        let mut shopping = Self { h, ranking, readings: 0, view: View::default() };
        shopping.look(&[ROD_OF_AGES], true);
        shopping
    }

    /// The backend ranks otherwise from now on, and something of no matter changed in the match.
    fn ranks(&mut self, ranking: Ranking) {
        *self.ranking.lock().expect("unpoisoned") = ranking;
        self.look(&[ROD_OF_AGES], true);
    }

    fn look(&mut self, items: &[u32], dead: bool) {
        const COMPONENTS: [u32; 3] = [1027, 1052, 1058];
        self.readings += 1;
        self.h.now += 1.0;
        let grabbed = self.h.grab(shows(Panel::None));
        self.see(grabbed);
        let items: Vec<u32> = items.iter().copied().chain([COMPONENTS[self.readings % 3]]).collect();
        let read = self.h.send(holding(&items, 648.0 + self.h.now, dead));
        self.see(read);
    }

    fn wants(&mut self, item: Option<&str>) -> Vec<Effect> {
        self.h.send(Event::Command(Command::Want(item.map(str::to_owned))))
    }

    /// Runs the analyses asked for, keeping what is drawn on the way.
    fn see(&mut self, mut effects: Vec<Effect>) {
        loop {
            if let Some(view) = rendered(&effects) {
                self.view = view.clone();
            }
            if work(&effects).is_none() {
                return;
            }
            effects = self.h.complete(&effects);
        }
    }

    fn body(&self) -> &Body {
        &self.view.panel.as_ref().expect("the Build panel").body
    }

    fn track(&self) -> &Track {
        let Body::Track(track) = self.body() else { panic!("the shop: {:?}", self.body()) };
        track
    }

    fn strip(&self) -> &Strip {
        let Body::Strip(strip) = self.body() else { panic!("the strip: {:?}", self.body()) };
        strip
    }

    /// What to buy next, and the tie said beside it.
    fn next(&self) -> (&str, Option<&str>) {
        let Main::Buy(hero) = &self.track().main else { panic!("something to buy: {:?}", self.track().main) };
        (hero.slot.piece.as_ref().expect("an item").id.as_str(), hero.tie.as_deref())
    }

    /// What the shop says above the next item.
    fn notes(&self) -> Vec<(&str, &str, Option<&str>)> {
        self.track().notes.iter().map(said).collect()
    }
}

fn said(note: &Note) -> (&str, &str, Option<&str>) {
    (&note.title, &note.text, note.action.as_ref().and_then(|action| action.item.as_deref()))
}

fn ranked(ranking: &Ranking) -> ItemsResponse {
    let mut shop: ItemsResponse = fixture("items_opening");
    by_win_rate(&mut shop.recommendations, |rec| &rec.score);
    let template = shop.recommendations.remove(0);
    shop.recommendations = ranking
        .iter()
        .map(|(id, score, chance, against)| {
            let mut rec = template.clone();
            (rec.item_id, rec.display_name) = ((*id).into(), String::new());
            rec.score.composite_score = *score;
            rec.score.association_mean_logit = score - against;
            rec.score.win_probability_over_next = Some(*chance);
            rec.score.reasons = vec![Reason {
                code: "enemy_mechanics".into(),
                message: String::new(),
                delta_logit: *against,
                related_id: None,
                related_kind: None,
            }];
            rec.score.power_score = None;
            rec
        })
        .collect();
    (shop.build_filter, shop.riemann_build) = (BuildFilter::Matched, None);
    shop.core_builds.clear();
    shop.planned_path.clear();
    shop
}

const RABADON_FIRST: [(&str, f64, f64, f64); 2] =
    [("rabadon_s_deathcap", 0.10, 0.9, 0.0), ("void_staff", 0.04, 0.9, 0.0)];

#[test]
fn a_build_that_moves_on_says_what_it_replaced_and_why_until_the_next_purchase() {
    let mut shop = Shopping::new(RABADON_FIRST.to_vec());
    assert_eq!((shop.next().0, shop.notes().len()), ("rabadon_s_deathcap", 0));

    shop.ranks(vec![("void_staff", 0.20, 0.95, 0.16), ("rabadon_s_deathcap", 0.10, 0.9, 0.0)]);
    assert_eq!(shop.next().0, "void_staff");
    let told = (
        "Cajado do Vazio no lugar de Capuz da Morte de Rabadon",
        "Rende 2,5 a mais contra este time",
        Some("rabadon_s_deathcap"),
    );
    assert_eq!(shop.notes(), [told]);

    shop.look(&[ROD_OF_AGES], false);
    assert_eq!(shop.notes(), [told], "just back in the fountain");
    shop.h.now += 3.0;
    shop.look(&[ROD_OF_AGES], false);
    assert_eq!(shop.strip().note.as_ref().map(said), Some(told), "news");
    let later = shop.h.after(NEWS_S);
    shop.see(later);
    assert_eq!(shop.strip().note, None, "no news any more");
    shop.look(&[ROD_OF_AGES], true);
    assert_eq!(shop.notes(), [told], "the shop still says it");

    *shop.ranking.lock().expect("unpoisoned") = vec![("rabadon_s_deathcap", 0.10, 0.9, 0.0)];
    shop.look(&[ROD_OF_AGES, VOID_STAFF], true);
    assert_eq!((shop.next().0, shop.notes().len()), ("rabadon_s_deathcap", 0), "a purchase is no change of mind");
}

#[test]
fn an_item_the_data_can_hardly_tell_from_the_next_one_does_not_take_its_place() {
    let mut shop = Shopping::new(RABADON_FIRST.to_vec());
    shop.ranks(vec![("void_staff", 0.11, 0.55, 0.0), ("rabadon_s_deathcap", 0.10, 0.9, 0.0)]);
    assert_eq!(shop.next(), ("rabadon_s_deathcap", Some("Quase empatado com Cajado do Vazio")));
    assert!(shop.notes().is_empty(), "nothing changed: {:?}", shop.notes());
    shop.ranks(vec![("void_staff", 0.14, 0.7, 0.0), ("rabadon_s_deathcap", 0.10, 0.9, 0.0)]);
    assert_eq!((shop.next(), shop.notes().len()), (("void_staff", None), 1));
}

#[test]
fn what_the_player_wants_next_leads_at_once_and_until_a_purchase() {
    let mut shop = Shopping::new(RABADON_FIRST.to_vec());
    let wanted = shop.wants(Some("void_staff"));
    assert!(work(&wanted).is_none(), "it changes no ranking");
    shop.see(wanted);
    assert_eq!(shop.next().0, "void_staff");
    let told = ("Você manteve Cajado do Vazio", "Capuz da Morte de Rabadon renderia 1,5 a mais", None);
    assert_eq!(shop.notes(), [told]);
    shop.ranks(RABADON_FIRST.to_vec());
    assert_eq!(shop.next().0, "void_staff", "also in the next analysis");

    for refused in ["rod_of_ages", "not_an_item"] {
        assert!(rendered(&shop.wants(Some(refused))).is_none(), "{refused}");
    }
    let back = shop.wants(None);
    shop.see(back);
    assert_eq!((shop.next().0, shop.notes().len()), ("rabadon_s_deathcap", 0));

    let wanted = shop.wants(Some("void_staff"));
    shop.see(wanted);
    let first = shop.wants(Some("rabadon_s_deathcap"));
    shop.see(first);
    assert_eq!((shop.next().0, shop.notes().len()), ("rabadon_s_deathcap", 0), "the first one is no choice");

    let wanted = shop.wants(Some("void_staff"));
    shop.see(wanted);
    *shop.ranking.lock().expect("unpoisoned") = vec![("shadowflame", 0.10, 0.9, 0.0), ("void_staff", 0.04, 0.9, 0.0)];
    shop.look(&[ROD_OF_AGES, RABADON], true);
    assert_eq!((shop.next().0, shop.notes().len()), ("shadowflame", 0), "bought: the backend leads again");
}

#[test]
fn an_item_that_leaves_the_shop_still_leads_while_the_player_wants_it() {
    let mut shop = Shopping::new(RABADON_FIRST.to_vec());
    let wanted = shop.wants(Some("void_staff"));
    shop.see(wanted);
    shop.ranks(vec![("rabadon_s_deathcap", 0.10, 0.9, 0.0), ("shadowflame", 0.04, 0.9, 0.0)]);
    assert_eq!(shop.next().0, "void_staff");
    assert_eq!(shop.notes()[0].1, "A sugestão é Capuz da Morte de Rabadon", "no number to compare it by");
}
