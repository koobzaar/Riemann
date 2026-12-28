//! The Build panel of ARAM: Mayhem.

use super::{
    super::*,
    every,
    moments::{ALL, COLLECTOR, DEAD, FIGHTING, INFINITY_EDGE, STACKING},
    stage::Moment,
    worth::{PLAIN, Worth},
};

fn pt() -> Locale {
    Locale::get("pt_br")
}

fn moment(name: &str) -> Moment {
    ALL.into_iter().find(|(known, _)| *known == name).expect("a situation").1
}

fn panel(moment: &Moment) -> PanelView {
    moment.view(pt()).panel.expect("no card is on screen")
}

fn track(moment: &Moment) -> Track {
    let Body::Track(track) = panel(moment).body else { panic!("the shop of a build") };
    *track
}

fn picker(moment: &Moment) -> Picker {
    let Body::Picker(picker) = panel(moment).body else { panic!("builds to pick from") };
    *picker
}

fn strip(moment: &Moment) -> Strip {
    let Body::Strip(strip) = panel(&Moment { around: FIGHTING, ..*moment }).body else { panic!("the strip") };
    *strip
}

fn hero(moment: &Moment) -> Hero {
    let Main::Buy(hero) = track(moment).main else { panic!("something to buy") };
    hero
}

fn coin(slots: &[Slot], item: &str) -> Option<CoinState> {
    let slot = slots.iter().find(|slot| slot.piece.as_ref().is_some_and(|piece| piece.id == item));
    slot.expect("a slot of the build").coin.as_ref().map(|coin| coin.state)
}

#[test]
fn the_ring_closes_and_the_strip_inverts_only_with_all_of_the_gold() {
    let with = |gold| {
        let moment = Moment { gold, ..DEAD };
        let line = hero(&moment).gold.expect("a price");
        (hero(&moment).slot.ring, line.text, line.ready, strip(&moment).ready)
    };
    assert_eq!(with(2880), (Some(82), "faltam 620 de ouro".into(), false, false));
    assert_eq!(with(3499), (Some(99), "faltam 10 de ouro".into(), false, false), "one minion short");
    assert_eq!(with(3500), (Some(100), "dá para comprar".into(), true, true));
}

#[test]
fn a_component_in_the_bag_is_not_paid_for_again() {
    let moment = Moment { bag: &["yun_tal_wildarrows", "b_f_sword"], gold: 2200, ..DEAD };
    assert_eq!(hero(&moment).slot.ring, Some(100), "3,500 less the 1,300 of the sword");
}

#[test]
fn buying_a_component_empties_no_ring_even_before_the_next_analysis() {
    let before = Moment { gold: 2200, ..DEAD };
    let after = Moment { bag: &["yun_tal_wildarrows", "b_f_sword"], gold: 900, ..DEAD };
    let drawn = |view: View| {
        let Some(Body::Track(track)) = view.panel.map(|panel| panel.body) else { panic!("the shop") };
        let Main::Buy(hero) = track.main else { panic!("something to buy") };
        (hero.slot.ring, hero.gold.map(|line| line.text))
    };
    let expected = (Some(62), Some("faltam 1.300 de ouro".to_owned()));
    assert_eq!(drawn(before.view(pt())), expected);
    assert_eq!(drawn(after.view_of(&before.analysis(pt()), &[], pt())), expected, "the analysis is of before");
    assert_eq!(drawn(after.view(pt())), expected);
}

#[test]
fn a_tear_is_a_coin_on_the_item_it_becomes_from_the_purchase_to_the_transformation() {
    let first = |name: &str| track(&moment(name)).first.map(|first| (first.name, first.slot.ring));
    let coin = |name: &str, item: &str| coin(&track(&moment(name)).slots, item);

    assert_eq!(first("dead_tear"), Some(("Lágrima da Deusa".into(), Some(100))), "before the item that costs more");
    assert_eq!(coin("dead_tear", "archangel_s_staff"), Some(CoinState::Buy));

    assert_eq!((first("dead_stacking"), coin("dead_stacking", "archangel_s_staff")), (None, Some(CoinState::Stacking)));

    assert_eq!(first("dead_second_waits"), None, "the shop does not sell a second one yet");
    assert_eq!(coin("dead_second_waits", "winter_s_approach"), Some(CoinState::Waiting));
    assert_eq!(coin("dead_second_waits", "archangel_s_staff"), Some(CoinState::Stacking));

    assert_eq!(first("dead_second_free").map(|(name, _)| name).as_deref(), Some("2ª Lágrima da Deusa"));
    assert_eq!(coin("dead_second_free", "seraph_s_embrace"), None, "nothing left to stack");
}

#[test]
fn the_strip_asks_for_the_tear_before_the_item() {
    let strip = strip(&moment("dead_tear"));
    assert_eq!((strip.title.as_str(), strip.ready), ("Lágrima da Deusa", true));
}

#[test]
fn a_sale_shows_what_leaves_and_its_account_ends_in_the_net_gain() {
    let panel = panel(&moment("dead_sale"));
    let Body::Track(track) = &panel.body else { panic!("the shop") };
    let Main::Sale(sale) = &track.main else { panic!("a sale") };
    assert_eq!((sale.sell.id.as_str(), sale.value.as_str()), ("yun_tal_wildarrows", "+1,4"));
    assert_eq!(track.slots[0].place, Place::Out);

    let why = &panel.why[0];
    let total = why.total.as_ref().map(|row| row.points.as_str());
    assert_eq!(total, Some("+1,4"), "not the +3,5 of the item bought in an empty slot");
    let last = why.rows.last().map(|row| (row.text.as_str(), row.points.as_str()));
    assert_eq!(last, Some(("Sem Flechatroz de Yun Tal", "−2,1")));
}

#[test]
fn an_item_an_augment_asks_for_comes_before_the_builds_on_offer() {
    let builds = moment("start_builds");
    assert!(picker(&builds).first.is_none());

    let shop = const { &[Worth { lifted: Some(("upgrade_collector", true)), ..COLLECTOR }, INFINITY_EDGE] };
    let first = picker(&Moment { shop, ..builds }).first.expect("asked for");
    assert_eq!(first.name, "A Coletora");
    assert!(first.text.contains("Aprimorar Coletora"), "{}", first.text);

    let under_way = picker(&Moment { bag: &["yun_tal_wildarrows"], ..builds });
    assert_eq!(under_way.first.map(|first| first.name).as_deref(), Some("Gume do Infinito"), "shopping goes on");
}

#[test]
fn the_strip_counts_the_builds_waiting_for_a_pick() {
    let strip = strip(&moment("start_builds"));
    assert_eq!((strip.title.as_str(), strip.detail.as_str()), ("Escolha a build", "4 opções"));
}

#[test]
fn every_number_on_the_panel_has_the_card_that_explains_it() {
    for (name, view) in every(pt()) {
        let Some(PanelView { body: Body::Track(track), why, .. }) = view.panel else { continue };
        let main = match &track.main {
            Main::Buy(hero) if !hero.value.is_empty() => hero.slot.piece.iter().collect(),
            Main::Sale(sale) => sale.buy.piece.iter().collect(),
            Main::Buy(_) | Main::Anvils(_) | Main::Rest { .. } => Vec::new(),
        };
        let rivals = track.rivals.iter().flat_map(|list| &list.rows).filter(|row| !row.value.is_empty());
        for piece in main.into_iter().chain(rivals.map(|row| &row.piece)) {
            assert!(why.iter().any(|card| card.piece.id == piece.id), "{name}: {}", piece.id);
        }
    }
}

#[test]
fn numbers_past_the_scale_stay_apart_on_it() {
    const BARE: Worth = Worth { games: 200, reach: 4.0, ..PLAIN };
    let shop = const {
        &[
            Worth { id: "infinity_edge", seen: 21.0, ..BARE },
            Worth { id: "the_collector", seen: 16.0, ..BARE },
            Worth { id: "bloodthirster", seen: -11.0, ..BARE },
        ]
    };
    let track = track(&Moment { shop, ..DEAD });
    let list = &track.rivals[0];
    let (zero, best) = list.axis.as_ref().map(|axis| (axis.zero, axis.best)).expect("a best item");
    let at: Vec<f64> = list.rows.iter().filter_map(|row| row.spread).map(|spread| spread.at).collect();
    assert!(0.0 < at[1] && at[1] < zero && zero < at[0] && at[0] < best && best < 1.0, "{at:?} {zero} {best}");
}

#[test]
fn a_resistance_is_told_only_when_they_ignore_some_of_it() {
    let worth = |armor| {
        let against = panel(&Moment { armor, ..DEAD }).against.expect("an enemy team");
        against.worth.into_iter().map(|worth| (worth.before, worth.after)).collect::<Vec<_>>()
    };
    assert_eq!(worth((78.0, 61.0)), [("78".to_owned(), "61".to_owned())]);
    assert!(worth((60.999_999, 60.999_998)).is_empty(), "noise of the game's numbers");
}

#[test]
fn a_build_followed_offers_no_boots_once_a_pair_is_owned() {
    assert_eq!(track(&DEAD).boots.len(), 2, "the most bought and the ones this team asks for");
    assert!(track(&STACKING).boots.is_empty());
}
