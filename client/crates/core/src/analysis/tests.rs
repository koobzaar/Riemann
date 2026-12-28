//! Analyses against the recorded backend, checking what the client asked and showed.

use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

use riemann_vision::{FrameColor, Title};

use super::*;
use crate::{
    api::{BuildSource, GameMode, ItemPool, ItemsResponse, LiveMapping, Rarity},
    testing::{ItemsAnswer, Reader, Recorded, Rewritten, fixture},
};

fn ryze(items: Vec<u32>) -> Match {
    Match {
        mode: GameMode::AramMayhem,
        arena: None,
        called: std::collections::BTreeMap::new(),
        alias: "ryze".into(),
        champion: "Ryze".into(),
        items,
        crit: None,
        clock: 900.0,
        is_dead: false,
        gold: 2600.4,
        enemies: None,
        allies: None,
        stats: None,
    }
}

fn work(game: Match) -> Work {
    Work {
        revision: 7,
        arena: None,
        game,
        offer: None,
        locale: Locale::get("pt_br"),
        reading: Locale::get("pt_br"),
        chosen: Vec::new(),
        binding: None,
        display: DisplayState::Shop,
        selected_core_build: None,
    }
}

fn analyzer(backend: Arc<impl Backend + 'static>) -> Analyzer {
    reading(backend, "")
}

/// An analyzer whose OCR reads every card as `text`.
fn reading(backend: Arc<impl Backend + 'static>, text: &str) -> Analyzer {
    Analyzer {
        backend,
        reader: Arc::new(Reader { text: text.to_owned(), ..Reader::default() }),
        catalog: Arc::new(Catalog::default()),
        last_items: Arc::default(),
        last_decision: Arc::default(),
        revision: Arc::new(AtomicU64::new(7)),
    }
}

/// Seraph's Embrace, Rod of Ages, Rabadon's Deathcap and three components.
const FULL_CORE: [u32; 6] = [3040, 6657, 3089, 1027, 1052, 2022];

#[test]
fn a_finished_core_asks_for_the_rest_of_the_build() {
    let backend = Arc::new(Recorded::default());
    let analyzer = analyzer(Arc::clone(&backend));
    let analysis = analyzer.run(&work(ryze(FULL_CORE.to_vec()))).expect("recorded responses");
    let items = analysis.items.expect("the Build panel is open");

    let requests = backend.requests();
    let shop = requests.iter().find(|r| r["item_pool"] == "shop").expect("shop asked");
    assert_eq!((shop["continue_after_core"].as_bool(), shop["plan_depth"].as_u64()), (Some(true), Some(3)));
    assert_eq!(shop["current_gold"], 2600, "whole gold");
    let boots = requests.iter().find(|r| r["item_pool"] == "boots").expect("no boots owned: boots asked");
    assert_eq!(boots["top_k"], 50);

    assert!(items.post_core && !items.complete);
    let path: Vec<(&str, bool)> = items.path.iter().map(|r| (r.id.as_str(), r.owned)).collect();
    assert_eq!(
        path,
        [
            ("seraph_s_embrace", true),
            ("rod_of_ages", true),
            ("rabadon_s_deathcap", true),
            ("riftmaker", false),
            ("actualizer", false),
            ("shadowflame", false),
        ],
        "six Legendaries, with no boots owned"
    );
    assert_eq!(items.shop[0].reason, "Quem faz esta build compra em seguida");
    let games = |row: &ItemRow| row.scored.as_ref().and_then(|scored| scored.games.clone()).unwrap_or_default();
    let boots: Vec<(&str, String)> = items.boots.iter().take(2).map(|r| (r.id.as_str(), games(r))).collect();
    let most_played = [("sorcerer_s_shoes", "1.663 jogos".into()), ("mercury_s_treads", "1.142 jogos".into())];
    assert_eq!(boots, most_played);
    assert!(items.matchup.is_some());
    assert_eq!(items.tear, None, "the Tear has already become Seraph's Embrace");

    analyzer.run(&work(ryze(FULL_CORE.to_vec()))).expect("second analysis");
    assert_eq!(backend.mapping_calls.load(Ordering::SeqCst), 1, "the catalog is fetched once per snapshot");
    assert_eq!(backend.requests().len(), requests.len(), "the same Build panel is not asked for again");
}

#[test]
fn an_answer_for_another_snapshot_drops_the_catalog() {
    let backend = Arc::new(Recorded { resynced: true, ..Recorded::default() });
    let analyzer = analyzer(backend);
    let result = analyzer.run(&work(ryze(FULL_CORE.to_vec())));
    assert!(matches!(result, Err(AnalysisError::SnapshotChanged)), "{result:?}");
    assert!(analyzer.catalog.cached(GameMode::AramMayhem).is_none());
}

#[test]
fn stale_work_stops_before_asking_for_rankings() {
    let backend = Arc::new(Recorded::default());
    let analyzer = analyzer(Arc::clone(&backend));
    analyzer.revision.store(8, Ordering::Release);
    assert!(matches!(analyzer.run(&work(ryze(FULL_CORE.to_vec()))), Err(AnalysisError::Stale)));
    assert!(backend.requests().is_empty());
}

fn known(id: &str, name: &str) -> WorkCard {
    WorkCard::Known(id.to_owned(), name.to_owned())
}

fn typed(text: &str) -> WorkCard {
    WorkCard::Corrected(text.to_owned())
}

fn unread() -> WorkCard {
    framed(None)
}

/// A card still to read, in a frame of `color`.
fn framed(color: Option<FrameColor>) -> WorkCard {
    let title = Arc::new(Title::new(1, 1, vec![255; 3]).expect("sized"));
    WorkCard::Unread(Face { title, description: None, color })
}

/// ADAPt and Apex Inventor under one name, as Dual Wield and Double Strike are in Portuguese: the
/// recorded ranking is of these.
fn namesakes(mapping: &mut LiveMapping) {
    let shared = mapping.augment_name("adapt", "pt_br");
    mapping.augment_names.entry("apex_inventor".into()).or_default().insert("pt_br".into(), shared);
    let rarities = [("adapt", Rarity::Silver), ("apex_inventor", Rarity::Prismatic)];
    mapping.augment_rarities = rarities.into_iter().map(|(id, rarity)| (id.to_owned(), rarity)).collect();
}

fn offer_of(cards: Vec<WorkCard>, chosen: &[&str]) -> Work {
    let mut w = work(ryze(vec![6657]));
    w.display = DisplayState::Hidden;
    w.chosen = chosen.iter().map(|id| (*id).to_owned()).collect();
    w.offer = Some(WorkOffer { cards, removal: false });
    w
}

fn ids(offered: &Offered) -> Vec<Option<&str>> {
    offered.titles.iter().map(|title| title.as_ref().map(|(id, _)| id.as_str())).collect()
}

#[test]
fn two_augments_of_one_name_are_each_the_one_of_its_frame() {
    let backend = Arc::new(Rewritten { mapping: namesakes, ..Rewritten::items(Box::new(|_| None)) });
    let brain = || known("big_brain", "Inteligência Essencial");
    let cards = vec![framed(Some(FrameColor::Prismatic)), framed(Some(FrameColor::Silver)), brain()];
    let analyzer = reading(Arc::clone(&backend), "ADAPte-se");
    let offered = analyzer.run(&offer_of(cards, &[])).expect("recorded").offered.expect("an offer");
    assert_eq!(ids(&offered), [Some("apex_inventor"), Some("adapt"), Some("big_brain")]);
    assert_eq!((offered.status, offered.badges.len()), (OfferStatus::Ready, 3));

    // Without a frame that was seen, the augments held and the other cards still say which.
    let held = analyzer.run(&offer_of(vec![unread(), brain()], &["apex_inventor"])).expect("recorded");
    assert_eq!(ids(&held.offered.expect("an offer")), [Some("adapt"), Some("big_brain")]);
    let beside = vec![unread(), known("adapt", "ADAPte-se"), brain()];
    let beside = analyzer.run(&offer_of(beside, &[])).expect("recorded").offered.expect("an offer");
    assert_eq!(ids(&beside), [Some("apex_inventor"), Some("adapt"), Some("big_brain")]);

    let neither = analyzer.run(&offer_of(vec![unread(), brain()], &[])).expect("recorded").offered.expect("an offer");
    assert_eq!((ids(&neither), neither.status), (vec![None, Some("big_brain")], OfferStatus::CheckTitles));
    assert_eq!(neither.read[0].as_deref(), Some("ADAPte-se"), "for the player to say which");
}

fn shards(mapping: &mut LiveMapping) {
    for (id, name) in [("statanvil_hybrid", "Fragmento de Poder"), ("statanvil_haste", "Fragmento de Rapidez")] {
        mapping.shard_names.insert(id.into(), [("pt_br".to_owned(), name.to_owned())].into());
    }
}

#[test]
fn the_shards_of_a_stat_anvil_are_read_and_are_no_augments() {
    let backend = Arc::new(Rewritten { mapping: shards, ..Rewritten::items(Box::new(|_| None)) });
    let w = offer_of(vec![unread(), unread(), unread()], &[]);
    let offered =
        reading(Arc::clone(&backend), "FRAGMENTO DE PODER").run(&w).expect("recorded").offered.expect("cards");
    assert_eq!(offered.status, OfferStatus::NoAugments);
    assert_eq!(offered.shards.iter().map(|(index, _)| *index).collect::<Vec<_>>(), [0, 1, 2]);
    assert!(!offered.partial && offered.titles.iter().all(Option::is_none));
    assert!(offered.read.iter().all(Option::is_none), "nothing for the player to correct");
    assert_eq!(backend.recorded.resolve_calls.load(Ordering::SeqCst), 0);
    assert!(backend.recorded.offers.lock().expect("unpoisoned").is_empty(), "no ranking asked");

    // A backend that names no shard leaves them as cards that could not be read.
    let old = Arc::new(Recorded::default());
    let offered = reading(Arc::clone(&old), "Fragmento de Poder").run(&w).expect("recorded").offered.expect("cards");
    assert_eq!((offered.status, offered.shards.len(), offered.partial), (OfferStatus::CheckTitles, 0, true));
}

#[test]
fn augment_badges_land_on_their_cards() {
    let backend = Arc::new(Recorded::default());
    let mut w = work(ryze(vec![6657]));
    w.display = DisplayState::Hidden;
    w.offer = Some(WorkOffer {
        cards: vec![known("adapt", "ADAPte-se"), typed("Inventor Apex"), known("big_brain", "Inteligência Essencial")],
        removal: false,
    });
    let offered = analyzer(backend).run(&w).expect("recorded responses").offered.expect("an augment offer");
    assert_eq!(offered.status, OfferStatus::Ready);
    assert_eq!(offered.titles[1].as_ref().map(|t| t.0.as_str()), Some("apex_inventor"));
    let placed: Vec<(usize, usize)> = offered.badges.iter().map(|b| (b.rank, b.position)).collect();
    // The recorded ranking is big_brain, apex_inventor, adapt.
    assert_eq!(placed, [(1, 2), (2, 1), (3, 0)]);
}

#[test]
fn an_augment_the_backend_refuses_keeps_its_text_and_the_others_rank() {
    let backend = Arc::new(Rewritten { refused: &["Inventor Apexx"], ..Rewritten::items(Box::new(|_| None)) });
    let mut w = work(ryze(vec![6657]));
    w.display = DisplayState::Hidden;
    let cards =
        vec![known("adapt", "ADAPte-se"), typed("Inventor Apexx"), known("big_brain", "Inteligência Essencial")];
    w.offer = Some(WorkOffer { cards, removal: false });
    let offered = analyzer(Arc::clone(&backend)).run(&w).expect("an analysis").offered.expect("an augment offer");
    assert_eq!(
        (offered.backend, &offered.failed[..]),
        (Some(BackendFailure::Broken), &[(1, BackendFailure::Broken)][..])
    );
    assert_eq!(offered.read, [None, Some("Inventor Apexx".into()), None], "the player corrects what was typed");
    let placed: Vec<(usize, usize)> = offered.badges.iter().map(|b| (b.rank, b.position)).collect();
    assert_eq!(placed, [(1, 2), (2, 0)], "the cards that resolved still rank");

    let asked = backend.recorded.resolve_calls.load(Ordering::SeqCst);
    if let Some(offer) = w.offer.as_mut() {
        offer.cards[1] = WorkCard::Refused("Inventor Apexx".into());
    }
    let again = analyzer(Arc::clone(&backend)).run(&w).expect("an analysis").offered.expect("an augment offer");
    assert_eq!(backend.recorded.resolve_calls.load(Ordering::SeqCst), asked, "a refused text is not sent again");
    assert_eq!((again.failed, again.read), (offered.failed, offered.read));
}

#[test]
fn an_offer_is_ranked_against_the_enemies_of_the_match() {
    let backend = Arc::new(Recorded::default());
    let mut game = ryze(vec![6657]);
    game.enemies = Some(vec![crate::game::Other { alias: "jinx".into(), items: vec![6657] }]);
    let mut w = work(game);
    let cards = vec![known("adapt", "ADAPte-se"), typed("Inventor Apex"), known("big_brain", "Inteligência Essencial")];
    w.offer = Some(WorkOffer { cards, removal: false });
    analyzer(Arc::clone(&backend)).run(&w).expect("recorded");
    let offers = backend.offers.lock().expect("unpoisoned");
    assert_eq!(offers[0]["enemies"], serde_json::json!([{ "champion_id": "jinx", "item_ids": ["rod_of_ages"] }]));
    assert!(offers[0].get("current_gold").is_none());
}

#[test]
fn the_same_title_twice_is_not_ranked() {
    let backend = Arc::new(Recorded::default());
    let mut w = work(ryze(vec![6657]));
    w.display = DisplayState::Hidden;
    w.offer = Some(WorkOffer {
        cards: vec![known("adapt", "ADAPte-se"), known("adapt", "ADAPte-se"), typed("Cora sem do")],
        removal: false,
    });
    let offered = analyzer(backend).run(&w).expect("no ranking asked").offered.expect("an augment offer");
    assert_eq!(offered.status, OfferStatus::CheckTitles);
    assert!(offered.badges.is_empty());
    assert_eq!(offered.titles[2], None, "below the resolver's confidence");
}

#[test]
fn a_title_read_exactly_in_the_game_language_needs_no_backend() {
    let backend = Arc::new(Recorded::default());
    let mut w = work(ryze(vec![6657]));
    w.display = DisplayState::Hidden;
    w.reading = Locale::get("en_us");
    w.offer = Some(WorkOffer {
        cards: vec![unread(), known("adapt", "ADAPt"), known("apex_inventor", "Apex Inventor")],
        removal: false,
    });
    let offered = reading(Arc::clone(&backend), "BIG  BRAIN").run(&w).expect("recorded").offered.expect("an offer");
    assert_eq!(offered.titles[0], Some(("big_brain".to_owned(), "Big Brain".to_owned())), "the catalog's name");
    assert_eq!(backend.resolve_calls.load(Ordering::SeqCst), 0);
}

#[test]
fn a_card_that_may_have_changed_is_read_again_and_keeps_its_title_when_that_comes_to_nothing() {
    let mut w = work(ryze(vec![6657]));
    w.display = DisplayState::Hidden;
    let WorkCard::Unread(face) = unread() else { unreachable!("a card to read") };
    let (adapt, goliath) = (known("adapt", "ADAPte-se"), known("goliath", "Golias"));
    for (before, text) in [(goliath, "ADAPte-se"), (adapt.clone(), "ADAP"), (adapt, "")] {
        let changed = WorkCard::Changed(face.clone(), Box::new(before));
        let others = [known("apex_inventor", "Inventor Apex"), known("big_brain", "Inteligência Essencial")];
        w.offer = Some(WorkOffer { cards: [changed].into_iter().chain(others).collect(), removal: false });
        let analysis = reading(Arc::new(Recorded::default()), text).run(&w).expect("recorded responses");
        let titles = analysis.offered.expect("an augment offer").titles;
        assert_eq!(titles[0].as_ref().map(|title| title.0.as_str()), Some("adapt"), "read as {text:?}");
    }
}

#[test]
fn a_title_typed_in_the_player_language_resolves_while_the_game_shows_another() {
    let backend = Arc::new(Recorded::default());
    let mut w = work(ryze(vec![6657]));
    w.display = DisplayState::Hidden;
    w.reading = Locale::get("en_us");
    w.offer = Some(WorkOffer {
        cards: vec![typed("Inteligência Essencial"), typed("ADAPte-se"), typed("inventor apex")],
        removal: false,
    });
    let offered = analyzer(Arc::clone(&backend)).run(&w).expect("recorded").offered.expect("an offer");
    assert!(offered.titles.iter().all(Option::is_some), "{:?}", offered.titles);
    assert_eq!(offered.status, OfferStatus::Ready);
}

#[test]
fn an_augment_already_chosen_is_a_misread_card_not_an_offer() {
    let backend = Arc::new(Recorded::default());
    let mut w = work(ryze(vec![6657]));
    w.display = DisplayState::Hidden;
    w.chosen = vec!["adapt".into()];
    w.offer = Some(WorkOffer {
        cards: vec![known("adapt", "ADAPte-se"), typed("Inventor Apex"), known("big_brain", "Inteligência Essencial")],
        removal: false,
    });
    let offered = analyzer(backend).run(&w).expect("no ranking asked").offered.expect("an augment offer");
    assert_eq!(offered.status, OfferStatus::CheckTitles);
    assert!(offered.badges.is_empty());
}

#[test]
fn owned_boots_are_not_asked_for_again() {
    const BERSERKERS_GREAVES: u32 = 3006;
    let backend = Arc::new(Recorded::default());
    let items = analyzer(Arc::clone(&backend))
        .run(&work(ryze(vec![6657, BERSERKERS_GREAVES])))
        .expect("recorded responses")
        .items
        .expect("the Build panel is open");
    assert!(backend.requests().iter().all(|r| r["item_pool"] != "boots"));
    assert!(items.boots.is_empty());
}

#[test]
fn a_typed_title_the_backend_cannot_answer_now_is_asked_again() {
    let backend = Rewritten { resolve_down: true, ..Rewritten::items(Box::new(|_| None)) };
    let mut w = work(ryze(vec![6657]));
    w.display = DisplayState::Hidden;
    let cards =
        vec![known("adapt", "ADAPte-se"), typed("Inventor Apexx"), known("big_brain", "Inteligência Essencial")];
    w.offer = Some(WorkOffer { cards, removal: false });
    let offered = analyzer(Arc::new(backend)).run(&w).expect("an analysis").offered.expect("an augment offer");
    assert_eq!(offered.backend, Some(BackendFailure::Retry), "asked again soon");
    assert_eq!(offered.failed, [(1, BackendFailure::Retry)]);
    assert_eq!(offered.read, [None, Some("Inventor Apexx".into()), None], "the player corrects what was typed");
    let resolved: Vec<bool> = offered.titles.iter().map(Option::is_some).collect();
    assert_eq!(resolved, [true, false, true], "the titles that resolved without the backend stay");
}

#[test]
fn the_matchup_boots_show_apart_only_when_they_are_not_the_most_played() {
    let boots_with = |matchup: &'static str| -> ItemsAnswer {
        Box::new(move |request| {
            (request.item_pool == ItemPool::Boots).then(|| {
                let mut recorded: serde_json::Value = crate::testing::fixture("items_boots");
                recorded["matchup_boot"] =
                    serde_json::json!({"item_id": matchup, "reason_code": "marksmen", "count": 2});
                Ok(serde_json::from_value(recorded).expect("still the contract"))
            })
        })
    };
    let panel = |matchup: &'static str| {
        let backend = Rewritten::items(boots_with(matchup));
        analyzer(Arc::new(backend)).run(&work(ryze(vec![6657]))).expect("recorded").items.expect("the Build panel")
    };
    let apart = panel("plated_steelcaps").matchup_boot.expect("the enemy team asks for other boots");
    assert_eq!(apart.id, "plated_steelcaps");
    assert!(apart.reason.contains('2'), "{}", apart.reason);
    assert_eq!(panel("sorcerer_s_shoes").matchup_boot, None, "the most played already are those");
}

#[test]
fn a_picked_core_build_is_sent_even_after_the_first_legendary() {
    let picked = vec!["rod_of_ages".to_owned(), "archangel_s_staff".to_owned(), "actualizer".to_owned()];
    let sent = |items: Vec<u32>| {
        let backend = Arc::new(Recorded::default());
        let mut w = work(ryze(items));
        w.selected_core_build = Some(picked.clone());
        let analysis = analyzer(Arc::clone(&backend)).run(&w).expect("recorded");
        let shop = backend.requests().into_iter().find(|r| r["item_pool"] == "shop").expect("shop asked");
        (shop.get("selected_core_build").cloned(), analysis.items.expect("the Build panel"))
    };
    let (before, items) = sent(vec![1058]);
    assert_eq!(before, Some(serde_json::json!(picked)));
    assert!(items.builds.is_empty() && items.selected_build.as_ref() == Some(&picked), "picked: nothing to choose");
    let offered = analyzer(Arc::new(Recorded::default())).run(&work(ryze(vec![1058]))).expect("recorded");
    let builds = offered.items.expect("the Build panel").builds;
    let sources: Vec<BuildSource> = builds.iter().map(|b| b.source).collect();
    assert_eq!(sources, [BuildSource::Popular, BuildSource::Popular, BuildSource::Riemann]);
    let (after, _) = sent(vec![6657]);
    assert_eq!(after, Some(serde_json::json!(picked)), "the backend still receives the route after a purchase");
}

#[test]
fn a_finished_item_the_catalog_has_no_class_for_does_not_end_the_build() {
    let backend = Arc::new(Recorded::default());
    // Rod of Ages, Hextech Gunblade and Rite of Ruin.
    let analysis = analyzer(Arc::clone(&backend)).run(&work(ryze(vec![6657, 3146, 3430]))).expect("recorded");
    let items = analysis.items.expect("the panel");
    assert!(!items.complete && items.post_core && !items.shop.is_empty(), "the next item comes from past the core");
    let shops = backend.requests().into_iter().filter(|request| request["item_pool"] == "shop").count();
    assert_eq!(shops, 1, "asked once");
}

#[test]
fn a_purchase_outside_the_picked_build_takes_the_place_of_its_last_item() {
    let picked = ["archangel_s_staff", "rabadon_s_deathcap", "actualizer"].map(str::to_owned);
    let sent = |items: Vec<u32>| {
        let backend = Arc::new(Recorded::default());
        let mut w = work(ryze(items));
        w.selected_core_build = Some(picked.to_vec());
        let items = analyzer(Arc::clone(&backend)).run(&w).expect("recorded").items.expect("the panel");
        let shop = backend.requests().into_iter().find(|request| request["item_pool"] == "shop").expect("asked");
        let left: Vec<String> = items.shop.iter().filter(|row| !row.required).map(|row| row.id.clone()).collect();
        (shop["selected_core_build"].clone(), left)
    };
    // The backend follows a build only when every Legendary owned is part of it.
    let (route, mut left) = sent(vec![6657]);
    assert_eq!(route, serde_json::json!(["rod_of_ages", "archangel_s_staff", "rabadon_s_deathcap"]));
    left.sort();
    assert_eq!(left, ["actualizer", "archangel_s_staff", "rabadon_s_deathcap"], "all of it is still to buy");

    // Seraph's Embrace is the Archangel's Staff of the build.
    let (route, left) = sent(vec![3040]);
    assert_eq!(route, serde_json::json!(picked));
    assert!(!left.contains(&"archangel_s_staff".to_owned()), "{left:?}");
}

#[test]
fn a_pick_the_shop_refuses_leaves_the_build() {
    let panel = |refused: &'static [&'static str]| {
        let backend = Rewritten::items(Box::new(move |request| {
            (request.item_pool == ItemPool::Shop).then(|| {
                let mut shop = fixture::<ItemsResponse>("items_opening");
                shop.refused_core_items = refused.iter().map(|id| (*id).to_owned()).collect();
                Ok(shop)
            })
        }));
        let mut w = work(ryze(vec![6657]));
        w.selected_core_build = Some(["rod_of_ages", "archangel_s_staff", "actualizer"].map(str::to_owned).to_vec());
        analyzer(Arc::new(backend)).run(&w).expect("recorded").items.expect("the Build panel")
    };
    let has = |items: &Items, id: &str| items.shop.iter().chain(&items.path).any(|row| row.id == id);
    let whole = panel(&[]);
    assert!(has(&whole, "archangel_s_staff") && has(&whole, "actualizer"));
    let rest = panel(&["archangel_s_staff"]);
    assert!(!has(&rest, "archangel_s_staff") && has(&rest, "actualizer") && rest.selected_build.is_some());
    assert_eq!(panel(&["archangel_s_staff", "actualizer"]).selected_build, None, "nothing of it is left to buy");
}

#[test]
fn the_purchases_after_the_core_are_the_plan_and_not_the_first_rows() {
    let backend = Rewritten::items(Box::new(|request| {
        (request.item_pool == ItemPool::Shop).then(|| {
            let mut shop = fixture::<ItemsResponse>("items_post_core");
            let steps = serde_json::json!([
                { "slot_index": 4, "item_id": "riftmaker", "evidence": "slot" },
                { "slot_index": 5, "item_id": "void_staff", "evidence": "all_fallback" },
            ]);
            shop.planned_path = serde_json::from_value(steps).expect("planned steps");
            Ok(shop)
        })
    }));
    let items =
        analyzer(Arc::new(backend)).run(&work(ryze(FULL_CORE.to_vec()))).expect("recorded").items.expect("the panel");
    let next: Vec<&str> = items.path.iter().filter(|row| !row.owned).map(|row| row.id.as_str()).collect();
    assert_eq!(next, ["riftmaker", "void_staff"]);
    assert_eq!(items.path[3].reason, items.shop[0].reason, "a ranked row keeps what it says");
}

#[test]
fn weapon_of_destiny_unbound_is_inferred_from_the_inventory() {
    let backend = Arc::new(Recorded::default());
    let mut w = work(ryze(vec![6657]));
    w.chosen = vec!["weapon_of_destiny".into()];
    analyzer(Arc::clone(&backend)).run(&w).expect("recorded");
    let shop = backend.requests().into_iter().find(|r| r["item_pool"] == "shop").expect("shop asked");
    assert_eq!(shop["augment_bindings"]["weapon_of_destiny_state"], "auto");
}

#[test]
fn an_older_catalog_without_item_classes_asks_for_the_shop_alone_and_owns_nothing() {
    let backend = Arc::new(Rewritten { mapping: |m| m.item_classes.clear(), ..Rewritten::items(Box::new(|_| None)) });
    let items = analyzer(Arc::clone(&backend)).run(&work(ryze(vec![6657]))).expect("recorded").items.expect("panel");
    let pools: Vec<serde_json::Value> = backend.recorded.requests().iter().map(|r| r["item_pool"].clone()).collect();
    assert_eq!(pools, ["shop"], "no boots: owned boots cannot be told apart");
    assert!(items.path.iter().all(|r| !r.owned), "no Legendary can be told apart either");
}

#[test]
fn boots_take_a_slot_of_the_build_and_five_legendaries_with_boots_finish_it() {
    let backend = Arc::new(Recorded::default());
    let analyzer = analyzer(Arc::clone(&backend));
    let with_boots = analyzer.run(&work(ryze(vec![3040, 6657, 3089, 3020, 1052, 2022]))).expect("recorded");
    let items = with_boots.items.expect("the Build panel");
    assert!(items.post_core && !items.complete);
    assert_eq!(items.path.len(), 5, "one slot is the boots'");

    let full = analyzer.run(&work(ryze(vec![3040, 6657, 3089, 3157, 4645, 3020]))).expect("recorded");
    let items = full.items.expect("the Build panel");
    assert!(items.complete && items.shop.is_empty(), "nothing left to buy");
}

#[test]
fn the_build_panel_is_reused_across_passive_gold_and_stat_noise_but_not_across_a_real_change() {
    let backend = Arc::new(Recorded::default());
    let analyzer = analyzer(Arc::clone(&backend));
    let mut w = work(ryze(vec![6657]));
    w.game.stats =
        Some(crate::api::PlayerStats { armor: 60.2, magic_resist: 40.0, max_health: 2000.0, basic_attack: None });
    let asked = |w: &Work| {
        let before = backend.requests().len();
        let items = analyzer.run(w).expect("recorded").items.expect("the Build panel");
        (backend.requests().len() > before, items.display)
    };
    assert_eq!(asked(&w), (true, DisplayState::Shop));
    w.game.gold += 5.0;
    w.game.stats.as_mut().expect("stats").armor = 60.7;
    w.display = DisplayState::Chip;
    assert_eq!(asked(&w), (false, DisplayState::Chip), "a second later, minimized");
    w.game.stats.as_mut().expect("stats").armor = 61.0;
    assert_eq!(asked(&w), (true, DisplayState::Chip), "a whole point of Armor");
    analyzer.catalog.forget();
    assert!(asked(&w).0, "another backend, under the same snapshot id");

    (w.game.items, w.game.gold) = (vec![3040, 6657, 3089, 3157, 4645], 3000.0);
    asked(&w);
    w.game.gold = 3299.0;
    assert!(!asked(&w).0, "within the same 300 gold");
    w.game.gold = 3300.0;
    assert!(asked(&w).0, "a full build sells and swaps by 300 gold");
}

#[test]
fn a_catalog_without_the_match_s_items_is_downloaded_again_once_the_backend_synced() {
    let backend = Arc::new(Rewritten {
        mapping: |m| {
            m.items.remove(&6657);
        },
        ..Rewritten::items(Box::new(|_| None))
    });
    let analyzer = analyzer(Arc::clone(&backend));
    let missing = |analyzer: &Analyzer| {
        matches!(analyzer.run(&work(ryze(vec![6657]))), Err(AnalysisError::Match(MatchError::CatalogMissing, _)))
    };
    assert!(missing(&analyzer) && missing(&analyzer));
    assert_eq!(backend.recorded.mapping_calls.load(Ordering::SeqCst), 1, "not synced yet: the same catalog");
    backend.synced.store(true, Ordering::SeqCst);
    let resynced = analyzer.run(&work(ryze(vec![6657])));
    assert!(matches!(resynced, Err(AnalysisError::SnapshotChanged)), "the titles resolved before are dropped too");
    missing(&analyzer);
    assert_eq!(backend.recorded.mapping_calls.load(Ordering::SeqCst), 2, "synced: downloaded again");
}

#[test]
fn only_a_failure_that_may_pass_is_asked_again() {
    use BackendFailure::{Broken, Retry};
    use SourceError as S;
    let cases = [
        (S::Status(404), Broken),
        (S::Status(422), Broken),
        (S::Status(408), Retry),
        (S::Status(429), Retry),
        (S::Status(503), Retry),
        (S::Status(500), Retry),
        (S::Timeout, Retry),
        (S::Unavailable("refused".into()), Retry),
        (S::Invalid("broken".into()), Broken),
    ];
    for (error, failure) in cases {
        assert_eq!(BackendFailure::of(&error), failure, "{error}");
    }
}

#[test]
fn a_late_snapshot_change_does_not_drop_a_newer_catalog() {
    let catalog = Catalog::default();
    let backend = Recorded::default();
    let old = catalog.current(&backend, GameMode::AramMayhem).expect("downloaded");
    catalog.forget();
    let newer = catalog.current(&backend, GameMode::AramMayhem).expect("downloaded again");
    catalog.forget_if_cached(&old);
    assert!(catalog.cached(GameMode::AramMayhem).is_some_and(|cached| Arc::ptr_eq(&cached, &newer)));
    catalog.forget_if_cached(&newer);
    assert!(catalog.cached(GameMode::AramMayhem).is_none());
}
