//! The recorded answers of the backend, damaged at random.

use std::sync::{Arc, Mutex, atomic::AtomicU64};

use serde_json::{Value, json};

use super::{
    super::{Around, DesignRect, Lead, View, compose},
    LANGUAGES, arena, stage, texts,
};
use crate::{
    analysis::{Analyzer, Catalog, Work, WorkCard, WorkOffer},
    api::{
        AugmentsRequest, AugmentsResponse, GameMode, Health, ItemPool, ItemsRequest, ItemsResponse, LiveMapping,
        PlayerStats, ResolveRequest, Resolved, read,
    },
    game::{Match, Other},
    i18n::Locale,
    rules::DisplayState,
    source::{Backend, SourceError},
    testing::{Dice, Reader, damage, fixture, past_core},
};

/// Some of the answers damaged, by a few rolls each.
struct Damaged(Mutex<Dice>);

impl Damaged {
    fn answer<T: serde::de::DeserializeOwned>(&self, mut answer: Value) -> Result<T, SourceError> {
        let mut dice = self.0.lock().expect("unpoisoned");
        for _ in 0..dice.roll(4) {
            damage(&mut answer, &mut dice);
        }
        read(answer)
    }
}

impl Backend for Damaged {
    fn health(&self) -> Result<Health, SourceError> {
        self.answer(fixture("health"))
    }

    fn mapping(&self, mode: GameMode) -> Result<LiveMapping, SourceError> {
        self.answer(fixture(&format!("live_mapping_{}", mode.as_str())))
    }

    fn arena(&self, _: &crate::arena::Request) -> Result<crate::arena::Decision, SourceError> {
        self.answer(fixture("arena_preparation"))
    }

    fn resolve_augment(&self, _: &ResolveRequest<'_>) -> Result<Resolved, SourceError> {
        self.answer(fixture("resolve_augment"))
    }

    fn items(&self, request: &ItemsRequest<'_>) -> Result<ItemsResponse, SourceError> {
        let mut answer: Value = fixture(match request.item_pool {
            ItemPool::Boots => "items_boots",
            _ if past_core(request) => "items_post_core",
            _ => "items_opening",
        });
        answer["matchup_boot"] = json!({ "item_id": "mercury_s_treads", "reason_code": "magic_damage", "count": 3 });
        answer["sell_suggestions"] = json!([{
            "sell_item_id": "rod_of_ages", "buy_item_id": "riftmaker", "trigger": "full_build_upgrade",
            "replacement_score": 0.21, "score_gain": 0.12, "net_gold_cost": 700,
        }]);
        self.answer(answer)
    }

    fn augments(&self, _: &AugmentsRequest<'_>) -> Result<AugmentsResponse, SourceError> {
        let mut answer: Value = fixture("augments");
        answer["recommendations"][0]["trio_matches"] = json!([{
            "partner_augment_ids": ["adapt", "goliath"], "missing_augment_ids": ["goliath"], "completed": false,
            "games": 84, "win_rate": 0.61, "shrunk_excess_logit": 0.2,
        }]);
        self.answer(answer)
    }
}

fn mayhem(seed: u64, locale: Locale) -> Option<View> {
    let mut dice = Dice(seed);
    let bags: [&[u32]; 4] =
        [&[], &[3070, 1052], &[3040, 6657, 3089, 1027, 1052, 2022], &[3040, 6657, 3089, 3135, 3020, 4633]];
    let bag = bags[dice.roll(bags.len())];
    let offered = ["big_brain", "adapt", "apex_inventor"].map(|id| WorkCard::Known(id.into(), id.into()));
    let cards = if dice.roll(3) == 0 { offered.to_vec() } else { Vec::new() };
    let on_screen: Vec<(DesignRect, bool)> = stage::cards(cards.len()).into_iter().map(|card| (card, true)).collect();
    let work = Work {
        revision: 1,
        arena: None,
        game: Match {
            mode: GameMode::AramMayhem,
            arena: None,
            called: std::collections::BTreeMap::new(),
            alias: "ryze".into(),
            champion: "Ryze".into(),
            items: bag.to_vec(),
            crit: None,
            clock: 900.0,
            is_dead: true,
            gold: 2600.4,
            enemies: Some(vec![Other { alias: "leona".into(), items: vec![3047] }]),
            allies: None,
            stats: Some(PlayerStats { armor: 80.0, magic_resist: 40.0, max_health: 2300.0, basic_attack: None }),
        },
        offer: (!cards.is_empty()).then_some(WorkOffer { cards, removal: false }),
        locale,
        reading: locale,
        chosen: vec!["overflow".into()],
        binding: None,
        display: DisplayState::Shop,
        selected_core_build: (dice.roll(3) == 0).then(|| vec!["rod_of_ages".into(), "archangel_s_staff".into()]),
    };
    let around = Around { minimized: dice.roll(3) == 0, news: true, gold: 2600, ..Around::default() };
    let lead = Lead { wanted: (dice.roll(3) == 0).then_some("void_staff"), replaced: Some("riftmaker") };
    let analyzer = Analyzer {
        backend: Arc::new(Damaged(Mutex::new(dice))),
        reader: Arc::new(Reader::default()),
        catalog: Arc::new(Catalog::default()),
        last_items: Arc::default(),
        last_decision: Arc::default(),
        revision: Arc::new(AtomicU64::new(1)),
    };
    let analysis = analyzer.run(&work).ok()?;
    Some(compose(Some(&analysis), &on_screen, lead, around, bag, locale))
}

fn arena_round(seed: u64, locale: Locale) -> Option<View> {
    let mut dice = Dice(seed);
    let (name, recorded) = [
        ("arena_ready", "arena_preparation"),
        ("arena_reroll", "arena_augment"),
        ("arena_upgrade", "arena_offer"),
        ("arena_shardholder", "arena_stat"),
    ][dice.roll(4)];
    let mut answer: Value = fixture(recorded);
    if recorded == "arena_preparation" {
        answer["shop"] = json!([answer["next_buy"], answer["boots"]]);
        answer["swap"] = answer["next_buy"].clone();
        answer["swap"]["sell"] = json!("black_cleaver");
        answer["run"]["active"] = json!(dice.roll(2) == 0);
    }
    let decision = Damaged(Mutex::new(dice)).answer(answer).ok()?;
    let (_, moment) = arena::ALL.iter().find(|(known, _)| *known == name).expect("a moment of the Arena");
    Some(moment.view_of(decision, locale))
}

#[test]
fn a_damaged_answer_never_breaks_the_overlay_nor_puts_nonsense_on_it() {
    let mut drawn = 0;
    for seed in 0..500 {
        println!("seed {seed}");
        let locale = Locale::get(LANGUAGES[(seed / 4 % 3) as usize]);
        let Some(view) = (if seed % 4 < 2 { mayhem(seed, locale) } else { arena_round(seed, locale) }) else {
            continue;
        };
        drawn += 1;
        let drawing = format!("{view:?}");
        for broken in ["NaN", "inf,", "inf)", "inf }"] {
            assert!(!drawing.contains(broken), "{broken} in {drawing}");
        }
        for (at, text) in texts(&view) {
            assert!(text.chars().filter(char::is_ascii_digit).count() <= 16, "{at}: {text}");
        }
    }
    assert!(drawn > 200, "{drawn}: most of them can still be read");
}
