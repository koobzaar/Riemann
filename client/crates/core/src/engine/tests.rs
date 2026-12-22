//! The engine driven through real frames (recorded in matches), a recorded Live Client
//! reading and the recorded backend, with the analyses it asks for actually run.

use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

use riemann_testdata::recorded_frame;
use riemann_vision::{Frame, Layout, MAYHEM, Panel, Size, inspect};
use serde_json::{Value, json};

use super::*;
use crate::{
    analysis::{AnalysisError, Analyzer, BackendFailure, Catalog, WorkCard},
    api::{BuildFilter, GameMode, ItemPool, ItemsResponse},
    source::SourceError,
    testing::{Reader, Recorded, Rewritten, fixture},
    view::{Body, DesignRect, View},
};

const QHD: Size = Size::new(2560, 1440);
/// The recorded Mayhem frames hold the card area of a 1440p client from here.
const MAYHEM_ORIGIN: (i32, i32) = (328, 256);
const KIWI: &str = include_str!("../../../testdata/recorded/kiwi_teams_16.23.json");
/// The active player's slot in the recorded reading.
const PLAYER: usize = 4;
const NEEDLESSLY_LARGE_ROD: u32 = 1058;
const HEXTECH_GUNBLADE: u32 = 3146;
const SHADOWFLAME: u32 = 4645;

mod arena;
mod build;
mod kept;
mod pick;

fn panel(name: &str) -> Panel {
    let image = recorded_frame(&format!("mayhem_{name}.png"));
    let frame = Frame::new(&image.rgb, image.width, image.height, Layout::Rgb, QHD, MAYHEM_ORIGIN).expect("sized");
    inspect(&frame, MAYHEM)
}

fn seen(name: &str) -> Capture {
    Capture::Seen { client: QHD, panel: panel(name) }
}

/// The capture rate among the effects.
fn rate(effects: &[Effect]) -> Option<CaptureRate> {
    effects.iter().find_map(|effect| match effect {
        Effect::Capture(order) => Some(order.rate),
        _ => None,
    })
}

/// The recorded reading with the player's inventory replaced.
fn recorded(items: &[u32]) -> Value {
    let mut data: Value = serde_json::from_str(KIWI).expect("recorded reading");
    data["allPlayers"][PLAYER]["items"] =
        items.iter().enumerate().map(|(slot, id)| json!({"itemID": id, "slot": slot})).collect();
    data
}

fn reading(items: &[u32]) -> Event {
    Event::Game(Ok(recorded(items)))
}

/// The match's reading at `clock`, with the player alive or dead.
fn moment(clock: f64, dead: bool) -> Event {
    holding(&[NEEDLESSLY_LARGE_ROD, HEXTECH_GUNBLADE], clock, dead)
}

fn holding(items: &[u32], clock: f64, dead: bool) -> Event {
    let mut data = recorded(items);
    data["gameData"]["gameTime"] = json!(clock);
    data["allPlayers"][PLAYER]["isDead"] = json!(dead);
    Event::Game(Ok(data))
}

struct Harness {
    engine: Engine,
    analyzer: Analyzer,
    reader: Arc<Reader>,
    now: f64,
}

impl Harness {
    /// A focused League window and a Mayhem match: Lee Sin with a component and a Legendary.
    fn in_match() -> Self {
        let mut harness = Self::with(Arc::new(Recorded::default()));
        harness.send(reading(&[NEEDLESSLY_LARGE_ROD, HEXTECH_GUNBLADE]));
        harness
    }

    /// A focused League window, before any reading.
    fn with(backend: Arc<dyn crate::source::Backend>) -> Self {
        let reader = Arc::new(Reader::default());
        let analyzer = Analyzer {
            backend,
            reader: Arc::clone(&reader) as Arc<dyn crate::source::TitleReader>,
            catalog: Arc::new(Catalog::default()),
            last_items: Arc::default(),
            last_decision: Arc::default(),
            revision: Arc::new(AtomicU64::new(0)),
        };
        let mut harness = Self {
            engine: Engine::new(Locale::get(if en() { "en_us" } else { "pt_br" }), None, true),
            analyzer,
            reader,
            now: 100.0,
        };
        harness.send(Event::Window(Some(Window { id: 1, focused: true, language: None })));
        harness
    }

    fn send(&mut self, event: Event) -> Vec<Effect> {
        let effects = self.engine.handle(event, self.now);
        // What the app does after every event: running work learns it is stale.
        self.analyzer.revision.store(self.engine.revision(), Ordering::Release);
        effects
    }

    /// A grab ordered in the current match.
    fn grab(&mut self, capture: Capture) -> Vec<Effect> {
        self.send(Event::Capture(self.engine.matches, capture))
    }

    fn after(&mut self, seconds: f64) -> Vec<Effect> {
        self.now += seconds;
        self.send(Event::Tick)
    }

    fn answer(&self, work: &Work) -> Event {
        Event::Analyzed(work.revision, self.analyzer.run(work).map(Box::new))
    }

    /// Runs the analysis the effects ask for and feeds its result back.
    fn complete(&mut self, effects: &[Effect]) -> Vec<Effect> {
        let answer = self.answer(work(effects).expect("an analysis was asked for"));
        self.send(answer)
    }

    /// Completes analyses until none is asked for; the effects of the last answer.
    fn settle(&mut self, mut effects: Vec<Effect>) -> Vec<Effect> {
        while work(&effects).is_some() {
            effects = self.complete(&effects);
        }
        // The runtime answers the work that newer work replaced, too.
        for (replaced, _) in self.engine.in_flight.clone() {
            self.send(Event::Analyzed(replaced, Err(AnalysisError::Stale)));
        }
        effects
    }

    /// The card on screen at `position`, as the controls window names it.
    fn card(&self, position: usize) -> u64 {
        self.engine.session.screen.offer.as_ref().expect("an offer").cards[position].fingerprint()
    }

    fn correct(&mut self, titles: [&str; 3]) -> Vec<Effect> {
        let mut first = Vec::new();
        for (position, text) in titles.into_iter().enumerate() {
            let card = self.card(position);
            let effects = self.send(Event::Command(Command::Correct { card, text: text.into() }));
            first.extend(effects);
        }
        first
    }
}

fn work(effects: &[Effect]) -> Option<&Work> {
    effects.iter().find_map(|e| if let Effect::Analyze(work) = e { Some(&**work) } else { None })
}

fn rendered(effects: &[Effect]) -> Option<&View> {
    effects.iter().find_map(|e| if let Effect::Render(view) = e { Some(&**view) } else { None })
}

/// The overlay UI renders these views in its tests (`app/ui/src/overlay/render.test.ts`), so
/// the file must hold what the engine draws.
fn en() -> bool {
    std::env::var_os("RIEMANN_UI_DUMP").is_some()
}
fn ui_fixture(name: &str, view: &impl serde::Serialize) {
    if let Some(dir) = std::env::var_os("RIEMANN_UI_DUMP") {
        let out = std::path::Path::new(&dir).join(format!("{name}.json"));
        let json = serde_json::to_string_pretty(view).expect("serializable");
        std::fs::write(out, json).expect("write UI fixture");
        return;
    }
    let path = format!("{}/../../app/ui/src/overlay/fixtures/{name}.json", env!("CARGO_MANIFEST_DIR"));
    let actual = serde_json::to_value(view).expect("serializable");
    let expected: Value = serde_json::from_str(&std::fs::read_to_string(&path).expect("the UI fixture")).expect("JSON");
    assert_eq!(
        actual,
        expected,
        "{path} must be:
{}",
        serde_json::to_string_pretty(&actual).expect("JSON")
    );
}

fn controls(effects: &[Effect]) -> Option<&Controls> {
    effects.iter().find_map(|e| if let Effect::Controls(controls) = e { Some(controls) } else { None })
}

/// The cards' names in the controls window.
fn names(effects: &[Effect]) -> Vec<Option<String>> {
    controls(effects).expect("updated").cards.iter().map(|card| card.name.clone()).collect()
}

/// The titles the recorded augment ranking answers for.
const TITLES: [&str; 3] = ["ADAPte-se", "Inventor Apex", "Inteligência Essencial"];

#[test]
fn unreadable_cards_are_read_again_and_corrected_ones_are_ranked() {
    let mut h = Harness::in_match();
    let asked = h.grab(seen("05-29"));
    let effects = h.complete(&asked);
    if en() {
        let retry = h.after(UNREADABLE_RETRY_S);
        h.complete(&retry);
        let first = h.correct(["ADAPt", "Apex Inventor", "Big Brain"]);
        let effects = h.settle(first);
        ui_fixture("mayhem_offer", rendered(&effects).expect("badges"));
        return;
    }
    assert_eq!(h.reader.reads(), 3);
    assert_eq!(names(&effects), [None, None, None]);

    assert!(work(&h.after(UNREADABLE_RETRY_S / 2.0)).is_none(), "the retry waits for a newer frame");
    let retry = h.after(UNREADABLE_RETRY_S / 2.0);
    h.complete(&retry);
    assert_eq!(h.reader.reads(), 6, "every unreadable card is read again");

    // The first correction is analyzed at once; the others arrive while it runs.
    let first = h.correct(TITLES);
    let superseded = h.answer(work(&first).expect("analyzed at once"));
    let effects = h.send(superseded);
    assert!(rendered(&effects).is_none(), "a superseded answer is dropped");
    let effects = h.complete(&effects);
    assert_eq!(h.reader.reads(), 6, "corrected cards are not read");

    let view = rendered(&effects).expect("badges");
    let Panel::Offer(offer) = panel("05-29") else { panic!("an offer") };
    let placed: Vec<(bool, DesignRect)> = view.badges.iter().map(|b| (b.first, b.card)).collect();
    let card = |i: usize| DesignRect::of(offer.cards[i].bounds, QHD);
    // The recorded ranking is big_brain, adapt, apex_inventor.
    assert_eq!(placed, [(true, card(2)), (false, card(0)), (false, card(1))]);
    assert_eq!(names(&effects), TITLES.map(|t| Some(t.to_owned())));
    ui_fixture("mayhem_offer", view);

    assert!(h.grab(seen("05-29")).is_empty(), "the same screen changes nothing");
    assert!(work(&h.after(1.0)).is_none(), "nothing left to retry");
}

#[test]
fn corrections_belong_to_the_card_they_were_typed_for() {
    let mut h = Harness::in_match();
    let asked = h.grab(seen("05-29"));
    h.complete(&asked);
    let first = h.correct(TITLES);
    h.settle(first);

    let gone = h.card(1);
    let rerolled = h.grab(seen("08-48"));
    h.complete(&rerolled);
    let rerolled = work(&rerolled).expect("a new offer is analyzed");
    assert!(rerolled.offer.as_ref().expect("cards").cards.iter().all(|c| matches!(c, WorkCard::Unread(_))));

    let late = h.send(Event::Command(Command::Correct { card: gone, text: TITLES[1].into() }));
    assert!(work(&late).is_none() && h.engine.session.screen.corrections.is_empty(), "typed for a card gone");
}

#[test]
fn a_title_that_never_resolves_is_read_less_and_less_often() {
    let mut h = Harness::in_match();
    let frame = seen("05-29");
    let asked = h.grab(frame.clone());
    h.complete(&asked);
    let mut waits = Vec::new();
    for _ in 0..6 {
        let failed_at = h.now;
        let retry = loop {
            h.now += 0.125;
            let effects = h.grab(frame.clone());
            if work(&effects).is_some() {
                break effects;
            }
        };
        waits.push(h.now - failed_at);
        h.complete(&retry);
    }
    assert_eq!(waits, [0.25, 0.5, 1.0, 2.0, 4.0, 4.0]);

    let other = h.grab(seen("08-48"));
    h.complete(&other);
    assert!(work(&h.after(UNREADABLE_RETRY_S)).is_some(), "another offer starts over");
}

/// The 05-29 offer with a badge on each card.
fn ranked() -> Harness {
    ranked_in(Harness::in_match())
}

fn ranked_in(mut h: Harness) -> Harness {
    let asked = h.grab(seen("05-29"));
    h.complete(&asked);
    let first = h.correct(TITLES);
    let effects = h.settle(first);
    assert_eq!(rendered(&effects).expect("badges").badges.len(), 3);
    h
}

fn shows(panel: Panel) -> Capture {
    Capture::Seen { client: QHD, panel }
}

#[test]
fn a_tooltip_over_every_title_leaves_the_badges_for_as_long_as_it_stays() {
    let mut h = ranked();
    let hidden = seen("tooltip");
    for _ in 0..80 {
        h.now += 0.125;
        let effects = h.grab(hidden.clone());
        assert!(rendered(&effects).is_none() && work(&effects).is_none());
    }
    let effects = h.grab(seen("05-29"));
    assert!(rendered(&effects).is_none() && work(&effects).is_none(), "nothing happened");
}

#[test]
fn a_lone_shape_that_may_be_a_card_keeps_the_badges_only_for_a_moment() {
    let mut h = ranked();
    let shape = || shows(Panel::Blocked(Blocked::Incomplete));
    assert!(rendered(&h.grab(shape())).is_none());
    h.now += INCOMPLETE_GRACE_S - 0.1;
    assert!(rendered(&h.grab(shape())).is_none(), "within the grace");
    h.now += 0.1;
    let effects = h.grab(shape());
    assert!(rendered(&effects).expect("redrawn").badges.is_empty());
}

#[test]
fn a_reroll_takes_one_badge_and_the_others_keep_their_places_while_it_is_read() {
    let mut h = ranked();
    let (Panel::Offer(mut offer), Panel::Offer(other)) = (panel("05-29"), panel("08-48")) else { panic!("two offers") };
    let [first, second, _] = &offer.cards[..] else { panic!("three cards") };
    let moving = Panel::Partial(vec![Some(first.clone()), Some(second.clone()), None]);
    let effects = h.grab(shows(moving));
    assert!(rendered(&effects).is_none() && work(&effects).is_none(), "the card turns under its badge");

    offer.cards[2] = other.cards[2].clone();
    let effects = h.grab(shows(Panel::Offer(offer.clone())));
    let places = |effects: &[Effect]| -> Vec<(String, bool)> {
        let view = rendered(effects).expect("redrawn");
        view.badges.iter().map(|badge| (badge.name.clone(), badge.rank.is_some())).collect()
    };
    let left = |placed: bool| TITLES[..2].iter().map(|name| ((*name).to_owned(), placed)).collect::<Vec<_>>();
    assert_eq!(places(&effects), left(true));
    let cards = &work(&effects).expect("the new card is read").offer.as_ref().expect("cards").cards;
    assert!(matches!(cards[..], [WorkCard::Known(..), WorkCard::Known(..), WorkCard::Unread(_)]), "{cards:?}");

    // The new card comes out unreadable: it could be the best, and the others wait a moment.
    assert!(rendered(&h.complete(&effects)).is_none());
    h.now += INCOMPLETE_GRACE_S;
    let effects = h.grab(shows(Panel::Offer(offer)));
    assert_eq!(places(&effects), left(false));
}

#[test]
fn an_offer_back_on_screen_has_its_badges_at_once() {
    let mut h = ranked();
    let closes = |h: &mut Harness| {
        let effects = h.grab(shows(Panel::None));
        assert!(rendered(&effects).is_none_or(|view| view.badges.is_empty()));
        h.settle(effects);
    };
    let reads = h.reader.reads();
    closes(&mut h);
    let effects = h.grab(seen("05-29"));
    assert_eq!(rendered(&effects).expect("redrawn").badges.len(), 3);
    h.settle(effects);
    assert_eq!(h.reader.reads(), reads, "its titles are known");

    closes(&mut h);
    let effects = h.grab(seen("08-48"));
    assert!(rendered(&effects).is_none_or(|view| view.badges.is_empty()), "another offer has none");
    h.settle(effects);
    closes(&mut h);
    let effects = h.grab(seen("05-29"));
    assert!(rendered(&effects).is_none_or(|view| view.badges.is_empty()), "only the last offer is kept");
}

#[test]
fn a_new_catalog_reanalyzes_and_a_silent_live_client_ends_the_match_after_the_grace() {
    let mut h = Harness::in_match();
    let asked = h.grab(seen("05-29"));
    let effects = h.complete(&asked);
    assert!(effects.contains(&Effect::CheckHealth(h.engine.backends)), "something is shown");
    let later = h.after(HEALTH_EVERY_S);
    assert!(!later.contains(&Effect::CheckHealth(h.engine.backends)), "one check at a time");
    h.settle(later);
    let effects = h.send(Event::Health(h.engine.backends, Some("snap_newer".into())));
    assert!(work(&effects).is_some(), "a re-synced backend ranks again");
    assert!(rendered(&effects).is_none(), "what is shown stays until then");

    h.settle(effects);
    let effects = h.send(Event::Game(Err(SourceError::Timeout)));
    assert!(rendered(&effects).is_none() && rate(&effects).is_none(), "one reading that failed hides nothing");
    assert_eq!(h.engine.status(), &Status::LiveUnavailable);
    assert!(controls(&h.after(DISCONNECT_GRACE_S - 0.5)).is_none_or(|c| c.mode.is_some()), "the match holds");
    let effects = h.after(0.5);
    assert_eq!(controls(&effects).expect("updated").mode, None, "and ends after the grace");
    assert_eq!(rendered(&effects), Some(&View::default()), "nothing is shown over a game that stopped answering");
    assert!(rate(&effects) == Some(CaptureRate::Off));
}

#[test]
fn an_outage_of_the_game_leaves_the_status_as_it_was() {
    let mut h = Harness::in_match();
    let asked = h.grab(shows(Panel::None));
    h.settle(asked);
    h.send(Event::Game(Err(SourceError::Timeout)));
    assert_eq!(h.engine.status(), &Status::LiveUnavailable);
    h.send(reading(&[NEEDLESSLY_LARGE_ROD, HEXTECH_GUNBLADE]));
    assert_eq!(h.engine.status(), &Status::Recommendations);
}

#[test]
fn weapon_of_destiny_binds_to_the_first_legendary_bought() {
    let mut h = Harness::in_match();
    // The first reading came before any catalog: the first analysis' catalog sees the Legendary.
    let asked = h.grab(Capture::Seen { client: QHD, panel: Panel::None });
    h.settle(asked);
    h.now += 1.0;
    let bought = h.send(reading(&[SHADOWFLAME, NEEDLESSLY_LARGE_ROD, HEXTECH_GUNBLADE]));
    h.settle(bought);

    let effects = h.send(Event::Command(Command::Chosen(vec!["weapon_of_destiny".into()])));
    let binding = work(&effects).expect("analyzed").binding.clone();
    assert_eq!(binding, Some(locked("hextech_gunblade".into())));
    assert!(controls(&effects).expect("updated").weapon.is_some());
}

#[test]
fn titles_are_read_in_the_game_language_and_written_in_the_player_language() {
    let mut h = Harness::in_match();
    let english = Locale::get("en_us");
    let effects = h.send(Event::Window(Some(Window { id: 1, focused: true, language: Some(english) })));
    assert!(effects.contains(&Effect::Reading(english)), "the reader follows the game");
    let effects = h.grab(seen("05-29"));
    let asked = work(&effects).expect("an analysis was asked for");
    assert_eq!((asked.reading, asked.locale), (english, Locale::get("pt_br")));

    let effects = h.send(Event::Window(None));
    assert!(effects.contains(&Effect::Reading(Locale::get("pt_br"))), "no game: the player's language");
}

#[test]
fn a_typed_title_that_matches_nothing_waits_for_the_player_instead_of_retrying() {
    let mut h = Harness::in_match();
    let asked = h.grab(seen("05-29"));
    h.complete(&asked);
    let typos = h.correct(["ADAPtese", "Inventr Apex", "Inteligencia Esencial"]);
    let superseded = h.answer(work(&typos).expect("analyzed at once"));
    let effects = h.send(superseded);
    h.settle(effects);
    assert!(work(&h.after(1.0)).is_none(), "the same text cannot resolve on a retry");
}

#[test]
fn an_empty_snapshot_from_a_starting_backend_keeps_the_catalog() {
    let mut h = Harness::in_match();
    let asked = h.grab(seen("05-29"));
    h.complete(&asked);
    let effects = h.send(Event::Health(h.engine.backends, Some(String::new())));
    assert!(!effects.contains(&Effect::ForgetCatalog) && work(&effects).is_none());
}

#[test]
fn titles_unread_while_the_reader_loaded_are_read_as_soon_as_it_is_ready() {
    let mut h = Harness::in_match();
    let asked = h.grab(seen("05-29"));
    h.complete(&asked);
    assert_eq!(h.reader.reads(), 3);
    let ready = h.send(Event::ReaderReady);
    assert!(work(&ready).is_some(), "no wait for the retry");
}

#[test]
fn an_overlay_switched_off_before_launch_captures_nothing() {
    let engine = &mut Engine::new(Locale::get("pt_br"), None, false);
    let effects = engine.handle(Event::Window(Some(Window { id: 1, focused: true, language: None })), 0.0);
    assert!(rate(&effects) == Some(CaptureRate::Off));
    assert!(controls(&effects).is_some_and(|c| !c.overlay));
}

#[test]
fn mayhem_folds_early_and_inventory_changes_cannot_reopen_the_panel_in_lane() {
    let mut h = Harness::with(Arc::new(Recorded::default()));
    h.send(moment(1.0, false));
    assert!(!h.engine.session.minimized);
    h.send(moment(20.0, false));
    assert!(h.engine.session.minimized, "the opening shop is over");

    h.send(moment(120.0, false));
    h.send(holding(&[HEXTECH_GUNBLADE], 121.0, false));
    assert!(h.engine.session.minimized, "losing a component is not a shopping window");
    h.send(moment(122.0, false));
    assert!(h.engine.session.minimized, "neither is gaining an item");

    h.send(moment(130.0, true));
    assert!(!h.engine.session.minimized, "shop while dead");
    h.send(moment(140.0, false));
    h.send(moment(142.0, false));
    assert!(!h.engine.session.minimized);
    h.send(holding(&[HEXTECH_GUNBLADE], 143.0, false));
    assert!(h.engine.session.minimized, "inventory changes cannot extend the respawn window");
}

#[test]
fn a_gold_drop_does_not_expand_the_panel_mid_fight() {
    let mut h = Harness::in_match();
    for (clock, gold) in [(748.0, 900.0), (749.0, 200.0)] {
        let mut data = recorded(&[NEEDLESSLY_LARGE_ROD, HEXTECH_GUNBLADE]);
        data["gameData"]["gameTime"] = json!(clock);
        data["activePlayer"]["currentGold"] = json!(gold);
        h.send(Event::Game(Ok(data)));
    }
    assert!(h.engine.session.minimized);
}

#[test]
fn a_click_on_the_panel_holds_until_the_buy_window_changes() {
    let mut h = Harness::in_match();
    assert!(h.engine.session.minimized, "alive past the opening: closed");
    h.send(moment(748.0, true));
    assert!(!h.engine.session.minimized, "dead: open");
    h.send(Event::Command(Command::TogglePanel));
    h.send(moment(749.0, true));
    h.send(moment(750.0, false));
    assert!(h.engine.session.minimized, "the click holds through the respawn window");
    h.send(Event::Command(Command::TogglePanel));
    h.send(moment(771.0, false));
    assert!(h.engine.session.minimized, "the window closing takes over the click");
}

#[test]
fn neeko_stays_neeko_in_disguise_and_a_rewound_clock_is_a_new_match() {
    let mut h = Harness::in_match();
    let mut data = recorded(&[NEEDLESSLY_LARGE_ROD, HEXTECH_GUNBLADE]);
    data["allPlayers"][PLAYER]["rawChampionName"] = json!("game_character_displayname_Neeko");
    h.send(Event::Game(Ok(data.clone())));
    data["gameData"]["gameTime"] = json!(748.0);
    data["allPlayers"][PLAYER]["rawChampionName"] = json!("game_character_displayname_Jinx");
    h.send(Event::Game(Ok(data)));
    assert_eq!(h.engine.session.game.as_ref().map(|g| g.alias.as_str()), Some("neeko"));

    h.engine.session.picks.chosen = vec!["goliath".into()];
    h.send(moment(744.0, false));
    assert_eq!(h.engine.session.picks.chosen, ["goliath"], "a reading a moment late is the same match");
    h.send(moment(700.0, false));
    assert!(h.engine.session.picks.chosen.is_empty(), "a clock far behind is a new match");
}

#[test]
fn only_a_legendary_binds_and_only_a_known_augment_is_chosen() {
    let mut h = Harness::in_match();
    let asked = h.grab(Capture::Seen { client: QHD, panel: Panel::None });
    h.settle(asked);

    h.send(Event::Command(Command::Bind("Hextech Gunblade".into())));
    assert_eq!(h.engine.session.picks.binding, Some(locked("hextech_gunblade".into())), "by its name");
    for refused in ["needlessly_large_rod", "Not an item"] {
        h.send(Event::Command(Command::Bind(refused.into())));
        assert!(matches!(&h.engine.status, Status::NoLegendary(text) if text == refused), "{refused}");
        assert_eq!(
            h.engine.session.picks.binding,
            Some(locked("hextech_gunblade".into())),
            "{refused} keeps the binding"
        );
    }
    h.send(Event::Command(Command::Bind(" ".into())));
    assert_eq!(h.engine.session.picks.binding, None, "an empty field unbinds");

    h.send(Event::Command(Command::Chosen(vec!["Goliath".into(), "Not an augment".into()])));
    assert!(matches!(&h.engine.status, Status::NoAugment(text) if text == "Not an augment"));
    assert!(h.engine.session.picks.chosen.is_empty(), "nothing is chosen from a list with an unknown name");

    let choose = |h: &mut Harness, texts: &[&str]| {
        h.send(Event::Command(Command::Chosen(texts.iter().map(|t| (*t).to_owned()).collect())));
    };
    // Double Strike and Dual Wield are both "Ataque Duplo".
    choose(&mut h, &["Ataque Duplo"]);
    assert!(matches!(&h.engine.status, Status::SharedAugment(text) if text == "Ataque Duplo"));
    assert!(h.engine.session.picks.chosen.is_empty());
    choose(&mut h, &["Dual Wield"]);
    choose(&mut h, &["Ataque Duplo", "Goliath"]);
    assert_eq!(h.engine.session.picks.chosen, ["dual_wield", "goliath"], "the shared name shown keeps the pick made");

    let picked = h.send(Event::Command(Command::Chosen(vec!["Double Strike".into(), "Dual Wield".into()])));
    let shown = controls(&picked).expect("shown").chosen.clone();
    assert_eq!(shown, ["Ataque Duplo", "Ataque Duplo"]);
    choose(&mut h, &["Ataque Duplo", "Ataque Duplo"]);
    assert_eq!(h.engine.session.picks.chosen, ["double_strike", "dual_wield"], "both picks survive their round trip");
    choose(&mut h, &["Ataque Duplo", "Double Strike"]);
    assert_eq!(h.engine.session.picks.chosen, ["dual_wield", "double_strike"], "a name typed out claims its own pick");
}

#[test]
fn a_missed_grab_keeps_the_build_panel_a_moment_and_an_unusable_game_hides_it() {
    let mut h = Harness::in_match();
    h.send(moment(748.0, true));
    let asked = h.grab(Capture::Seen { client: QHD, panel: Panel::None });
    let shown = h.settle(asked);
    assert!(rendered(&shown).is_some_and(|v| v.panel.is_some()), "dead: the Build panel shows");

    h.now += SAMPLE_MAX_AGE_S / 2.0;
    assert!(rendered(&h.grab(Capture::Missed)).is_none(), "a missed grab keeps it");
    let hidden = h.grab(Capture::Unusable);
    assert!(rendered(&hidden).is_some_and(|v| v.panel.is_none()), "a covered game hides it");

    let asked = h.grab(Capture::Seen { client: QHD, panel: Panel::None });
    h.settle(asked);
    h.now += SAMPLE_MAX_AGE_S;
    let missed = h.grab(Capture::Missed);
    assert!(rendered(&missed).is_some_and(|v| v.panel.is_none()), "misses past the last good frame hide it");
}

#[test]
fn a_lost_focus_hides_everything_and_the_titles_hold_until_it_returns() {
    let mut h = Harness::in_match();
    let asked = h.grab(seen("05-29"));
    h.complete(&asked);
    let first = h.correct(TITLES);
    h.settle(first);
    let reads = h.reader.reads();
    h.send(Event::Health(h.engine.backends, None));

    let away = h.send(Event::Window(Some(Window { id: 1, focused: false, language: None })));
    assert_eq!(rendered(&away), Some(&View::default()));
    assert!(rate(&away) == Some(CaptureRate::Off));
    let later = h.after(HEALTH_EVERY_S);
    assert!(!later.contains(&Effect::CheckHealth(h.engine.backends)), "nothing is shown");
    h.send(Event::Window(Some(Window { id: 1, focused: true, language: None })));
    let back = h.grab(seen("05-29"));
    let cards = &work(&back).expect("analyzed again").offer.as_ref().expect("the same cards").cards;
    assert!(cards.iter().all(|c| matches!(c, WorkCard::Known(..))), "{cards:?}");
    assert_eq!((h.reader.reads(), h.engine.session.screen.corrections.len()), (reads, 3));
}

#[test]
fn what_an_unusable_game_hid_is_back_with_the_next_frame() {
    let mut h = ranked();
    for away in [Capture::Unusable, Capture::Missed] {
        h.now += SAMPLE_MAX_AGE_S;
        assert_eq!(rendered(&h.grab(away)), Some(&View::default()));
        let effects = h.grab(seen("05-29"));
        let view = rendered(&effects).expect("redrawn");
        assert!(view.badges.len() == 3 && view.panel.is_some(), "{view:?}");
        h.settle(effects);
    }
    h.grab(Capture::Unusable);
    let effects = h.grab(seen("08-48"));
    let view = rendered(&effects).expect("redrawn");
    assert!(view.badges.is_empty() && view.panel.is_some(), "other cards: {view:?}");
}

#[test]
fn a_missed_grab_does_not_drop_the_first_reading_of_an_offer() {
    let mut h = Harness::in_match();
    let asked = h.grab(seen("05-29"));
    h.now += SAMPLE_MAX_AGE_S / 2.0;
    h.grab(Capture::Missed);
    h.complete(&asked);
    assert_eq!(h.engine.session.failures, 1, "read, though no title resolved");
}

#[test]
fn a_failed_or_stale_answer_keeps_what_is_shown_and_tries_again() {
    let mut h = Harness::in_match();
    h.send(moment(748.0, true));
    let asked = h.grab(Capture::Seen { client: QHD, panel: Panel::None });
    h.settle(asked);
    let bought = h.send(holding(&[NEEDLESSLY_LARGE_ROD, HEXTECH_GUNBLADE, SHADOWFLAME], 748.0, true));
    let revision = work(&bought).expect("a purchase is analyzed").revision;

    let failed = h.send(Event::Analyzed(revision, Err(AnalysisError::Source(SourceError::Timeout))));
    assert!(rendered(&failed).is_none(), "the Build panel stays");
    assert!(work(&h.after(RETRY_S / 2.0)).is_none());
    let retry = h.after(RETRY_S / 2.0);
    let answer = h.answer(work(&retry).expect("tried again"));

    h.now += SAMPLE_MAX_AGE_S + 0.1;
    assert!(rendered(&h.send(answer)).is_none(), "no frame since: the screen may have changed");
    assert!(work(&h.after(RETRY_S)).is_some(), "and it is tried again");
}

#[test]
fn mayhem_moves_between_shop_and_chip_without_asking_again() {
    let mut h = Harness::in_match();
    h.engine.session.picks.opening_done = true;
    h.send(moment(748.0, true));
    let asked = h.grab(Capture::Seen { client: QHD, panel: Panel::None });
    h.settle(asked);
    for (clock, dead, display) in [(749.0, false, DisplayState::Chip), (750.0, true, DisplayState::Shop)] {
        let effects = h.send(moment(clock, dead));
        assert_eq!(h.engine.session.display, display);
        assert!(work(&effects).is_none() && h.engine.session.shown.is_some(), "{display:?}");
    }
}

#[test]
fn an_item_choice_keeps_the_build_panel_and_samples_as_a_panel() {
    let mut h = Harness::in_match();
    h.send(moment(748.0, true));
    let asked = h.grab(Capture::Seen { client: QHD, panel: Panel::None });
    h.settle(asked);
    let effects = h.grab(Capture::Seen { client: QHD, panel: Panel::Blocked(Blocked::ItemSelection) });
    assert_eq!(rate(&effects), Some(CaptureRate::Panel(GameMode::AramMayhem)));
    assert!(rendered(&effects).is_none() && work(&effects).is_none(), "nothing changes");
}

/// The recorded opening. Builds are on offer until the first Legendary, and the one picked is
/// followed while every Legendary owned is part of it.
fn opening(request: &crate::api::ItemsRequest<'_>) -> Option<Result<ItemsResponse, SourceError>> {
    if request.item_pool != ItemPool::Shop {
        return None;
    }
    let mut response: ItemsResponse = fixture("items_opening");
    let owned = &request.context.current_items;
    let legendaries: Vec<&String> =
        owned.iter().filter(|id| ["rod_of_ages", "hextech_gunblade"].contains(&id.as_str())).collect();
    let picked = &request.selected_core_build;
    let followed = !picked.is_empty() && legendaries.iter().all(|id| picked.contains(id));
    response.selected_core_build_active = Some(followed);
    if followed {
        response.recommendations.retain(|rec| picked.contains(&rec.item_id) && !owned.contains(&rec.item_id));
        response.planned_path.retain(|step| picked.contains(&step.item_id) && !owned.contains(&step.item_id));
    }
    if followed || !legendaries.is_empty() {
        response.build_filter = BuildFilter::Matched;
        response.core_builds.clear();
        response.riemann_build = None;
    }
    Some(Ok(response))
}

#[test]
fn a_picked_core_build_holds_through_purchases_on_and_off_its_route() {
    let mut h = Harness::with(Arc::new(Rewritten::items(Box::new(opening))));
    h.send(holding(&[NEEDLESSLY_LARGE_ROD], 748.0, true));
    let asked = h.grab(Capture::Seen { client: QHD, panel: Panel::None });
    let shown = h.settle(asked);
    let panel = rendered(&shown).and_then(|v| v.panel.clone()).expect("the Build panel");
    ui_fixture("mayhem_picker", &panel);
    let Some(Body::Picker { builds, .. }) = panel.body else { panic!("the picker: {:?}", panel.body) };
    assert!(panel.switch_build.is_none());
    let picked = builds[0].ids.clone();

    let effects = h.send(Event::Command(Command::SelectBuild(picked.clone())));
    assert_eq!(work(&effects).expect("analyzed").selected_core_build.as_ref(), Some(&picked));
    let shown = h.settle(effects);
    let panel = rendered(&shown).and_then(|v| v.panel.clone()).expect("the Build panel");
    assert!(panel.switch_build.is_some() && matches!(panel.body, Some(Body::Track(_))), "{panel:?}");

    let effects = h.send(Event::Command(Command::SwitchBuild));
    assert_eq!(work(&effects).expect("analyzed").selected_core_build, None);
    h.settle(effects);
    let effects = h.send(Event::Command(Command::SelectBuild(picked.clone())));
    h.settle(effects);
    assert!(!h.engine.session.picks.opening_done, "a picked build is still the opening");

    let bought = h.send(holding(&[6657], 749.0, true));
    assert_eq!(work(&bought).expect("analyzed").selected_core_build.as_ref(), Some(&picked));
    let shown = h.settle(bought);
    let panel = rendered(&shown).and_then(|v| v.panel.clone()).expect("the Build panel");
    ui_fixture("mayhem_route", &panel);
    if en() {
        return;
    }
    assert_eq!(panel.switch_build.as_deref(), Some("↺ Soltar rota"));
    assert_eq!(h.engine.session.picks.selected_core_build.as_ref(), Some(&picked));
    assert!(h.engine.session.picks.opening_done);

    let diverged = h.send(holding(&[6657, HEXTECH_GUNBLADE], 750.0, true));
    let shown = h.settle(diverged);
    assert_eq!(h.engine.session.picks.selected_core_build.as_ref(), Some(&picked), "only the player lets go of it");
    let panel = rendered(&shown).and_then(|v| v.panel.clone()).expect("the Build panel");
    let Some(Body::Track(track)) = panel.body else { panic!("the picked build: {:?}", panel.body) };
    assert!(panel.switch_build.is_some(), "the button that lets go of it");
    let ahead: Vec<(&str, bool)> =
        track.steps.iter().map(|tile| (tile.id.as_str(), tile.step == Some(crate::view::Step::Owned))).collect();
    let expected = [
        ("tear_of_the_goddess", false),
        ("rod_of_ages", true),
        ("hextech_gunblade", true),
        ("archangel_s_staff", false),
        ("actualizer", false),
    ];
    assert_eq!(ahead, expected, "what is left of the pick, after what is owned");
}

#[test]
fn an_offer_back_on_screen_leaves_the_build_panel_as_it_became_meanwhile() {
    let mut h = Harness::with(Arc::new(Rewritten::items(Box::new(opening))));
    h.send(holding(&[NEEDLESSLY_LARGE_ROD], 748.0, true));
    let mut h = ranked_in(h);
    let effects = h.grab(shows(Panel::None));
    let panel = rendered(&effects).and_then(|view| view.panel.clone()).expect("the Build panel");
    h.settle(effects);
    let Some(Body::Picker { builds, .. }) = panel.body else { panic!("the picker: {:?}", panel.body) };
    let effects = h.send(Event::Command(Command::SelectBuild(builds[0].ids.clone())));
    h.settle(effects);
    let effects = h.grab(seen("05-29"));
    let view = rendered(&effects).expect("redrawn");
    let panel = view.panel.as_ref().expect("the Build panel");
    assert!(view.badges.len() == 3 && matches!(panel.body, Some(Body::Track(_))), "{panel:?}");
}

/// The 05-29 offer answered without a ranking: its middle card failed on the backend.
fn backend_failed(h: &mut Harness, failure: BackendFailure) -> Vec<Effect> {
    let asked = h.grab(seen("05-29"));
    let mut analysis = h.analyzer.run(work(&asked).expect("an analysis")).expect("recorded");
    let offered = analysis.offered.as_mut().expect("an offer");
    let adapt = Some(("adapt".into(), "ADAPte-se".into()));
    offered.titles = vec![adapt.clone(), None, adapt];
    offered.badges.clear();
    offered.backend = Some(failure);
    offered.failed = vec![(1, failure)];
    h.send(Event::Analyzed(analysis.revision, Ok(Box::new(analysis))))
}

#[test]
fn an_offer_the_backend_failed_on_is_asked_again_only_when_it_may_answer() {
    let mut h = Harness::in_match();
    let effects = backend_failed(&mut h, BackendFailure::Retry);
    assert_eq!(h.engine.status, Status::BackendUnavailable);
    assert_eq!(names(&effects).iter().flatten().count(), 2);
    assert!(work(&h.after(RETRY_S / 2.0)).is_none(), "the failed card is not an unreadable one");
    assert!(work(&h.after(RETRY_S / 2.0)).is_some());

    let mut h = Harness::in_match();
    backend_failed(&mut h, BackendFailure::Broken);
    assert_eq!(h.engine.status, Status::BackendUnavailable, "not an offer ready to read");
    assert!(work(&h.after(RETRY_S)).is_none(), "a broken answer is not asked for again");
}

#[test]
fn an_unreadable_card_beside_a_failed_one_is_still_read_again() {
    let mut h = Harness::in_match();
    let asked = h.grab(seen("05-29"));
    let mut analysis = h.analyzer.run(work(&asked).expect("an analysis")).expect("recorded");
    let offered = analysis.offered.as_mut().expect("an offer");
    offered.titles = vec![None, None, Some(("adapt".into(), "ADAPte-se".into()))];
    offered.read = vec![None, Some("Nada disso".into()), None];
    (offered.backend, offered.failed) = (Some(BackendFailure::Broken), vec![(1, BackendFailure::Broken)]);
    h.send(Event::Analyzed(analysis.revision, Ok(Box::new(analysis))));
    let retried = h.after(UNREADABLE_RETRY_S);
    let asked = work(&retried).expect("the first card's title comes from a newer frame").clone();
    let cards = &asked.offer.as_ref().expect("cards").cards;
    assert!(matches!(cards[0], WorkCard::Unread(_)));
    assert_eq!(cards[1], WorkCard::Refused("Nada disso".into()), "the refused text is not asked again");

    let mut analysis = h.analyzer.run(&asked).expect("recorded");
    let offered = analysis.offered.as_mut().expect("an offer");
    offered.titles = vec![None, None, Some(("adapt".into(), "ADAPte-se".into()))];
    (offered.read, offered.backend, offered.failed) = (vec![None; 3], None, Vec::new());
    h.send(Event::Analyzed(analysis.revision, Ok(Box::new(analysis))));
    let card = h.card(1);
    assert_eq!(
        h.engine.session.screen.read.get(&card).map(String::as_str),
        Some("Nada disso"),
        "an empty read keeps it"
    );

    let typed = h.send(Event::Command(Command::Correct { card, text: "Outra coisa".into() }));
    let cards = &work(&typed).expect("asked again").offer.as_ref().expect("cards").cards;
    assert_eq!(cards[1], WorkCard::Corrected("Outra coisa".into()), "a new text is asked");
}

#[test]
fn a_broken_answer_is_asked_for_again_later_than_one_that_did_not_come() {
    for (error, wait) in [(SourceError::Invalid("not Riemann".into()), BROKEN_RETRY_S), (SourceError::Timeout, RETRY_S)]
    {
        let mut h = Harness::in_match();
        let asked = h.grab(seen("05-29"));
        let revision = work(&asked).expect("an analysis").revision;
        h.send(Event::Analyzed(revision, Err(AnalysisError::Source(error))));
        assert_eq!(h.engine.status(), &Status::BackendUnavailable);
        assert!(work(&h.after(wait - 0.1)).is_none(), "{wait}");
        assert!(work(&h.after(0.1)).is_some(), "{wait}");
    }
}

#[test]
fn a_backend_that_stays_silent_is_asked_less_and_less_until_the_player_does_something() {
    let mut h = Harness::in_match();
    let mut asked = h.grab(shows(Panel::None));
    for wait in [1.0, 1.0, 2.0, 4.0, 5.0, 5.0] {
        let revision = work(&asked).expect("an analysis").revision;
        h.send(Event::Analyzed(revision, Err(AnalysisError::Source(SourceError::Timeout))));
        assert!(work(&h.after(wait - 0.1)).is_none(), "asked again before {wait} s");
        asked = h.after(0.1);
        h.grab(shows(Panel::None));
    }
    let revision = work(&asked).expect("an analysis").revision;
    h.send(Event::Analyzed(revision, Err(AnalysisError::Source(SourceError::Timeout))));
    assert!(work(&h.send(reading(&[HEXTECH_GUNBLADE]))).is_some(), "a change of items does not wait");
}

#[test]
fn an_answer_that_takes_long_is_told_and_the_note_stays_when_it_fails() {
    let mut h = Harness::in_match();
    let asked = h.grab(shows(Panel::None));
    assert!(rendered(&h.after(SLOW_AFTER_S - 0.1)).is_none());
    let bar = rendered(&h.after(0.1)).and_then(|view| view.panel.clone()).expect("a bar");
    assert!(bar.offline.is_some());
    h.grab(shows(Panel::None));
    let revision = work(&asked).expect("an analysis").revision;
    let failed = h.send(Event::Analyzed(revision, Err(AnalysisError::Source(SourceError::Timeout))));
    assert!(rendered(&failed).is_none(), "the note stands");
}

#[test]
fn an_analysis_that_panicked_is_tried_again_later_and_blames_no_backend() {
    let mut h = Harness::in_match();
    let asked = h.grab(seen("05-29"));
    let revision = work(&asked).expect("an analysis").revision;
    h.send(Event::Analyzed(revision, Err(AnalysisError::Panicked)));
    let later = h.after(BROKEN_RETRY_S - 0.1);
    assert!(work(&later).is_none());
    assert!(rendered(&later).is_none_or(|view| view.panel.as_ref().is_none_or(|bar| bar.offline.is_none())));
    assert!(work(&h.after(0.1)).is_some());
}

#[test]
fn the_bar_says_that_the_backend_does_not_answer_until_it_does() {
    let mut h = Harness::in_match();
    let asked = h.grab(shows(Panel::None));
    let failed = h.send(Event::Analyzed(
        work(&asked).expect("an analysis").revision,
        Err(AnalysisError::Source(SourceError::Timeout)),
    ));
    assert!(rendered(&failed).is_none(), "one failure is not worth a word");
    let retry = h.after(OFFLINE_AFTER_S);
    let bar = rendered(&retry).and_then(|view| view.panel.clone()).expect("a bar, with nothing else to show");
    assert!(bar.offline.is_some() && bar.minimized && bar.body.is_none(), "{bar:?}");

    h.grab(shows(Panel::None));
    let answered = h.complete(&retry);
    let bar = rendered(&answered).and_then(|view| view.panel.clone()).expect("the Build bar");
    assert!(bar.offline.is_none() && bar.preview.is_some(), "{bar:?}");
}

#[test]
fn a_resynced_backend_drops_the_catalog_once_while_the_new_one_is_on_its_way() {
    let mut h = Harness::in_match();
    let asked = h.grab(seen("05-29"));
    h.complete(&asked);
    let health = |h: &mut Harness, snapshot: &str| h.send(Event::Health(h.engine.backends, Some(snapshot.into())));
    let effects = health(&mut h, "snap_newer");
    let revision = work(&effects).expect("ranked again").revision;
    assert!(effects.contains(&Effect::ForgetCatalog));

    let again = health(&mut h, "snap_newer");
    assert!(!again.contains(&Effect::ForgetCatalog) && work(&again).is_none(), "the download is on its way");
    h.send(Event::Analyzed(revision, Err(AnalysisError::Source(SourceError::Invalid("broken".into())))));
    let after_broken = health(&mut h, "snap_newer");
    assert!(!after_broken.contains(&Effect::ForgetCatalog) && work(&after_broken).is_none());

    let newer = health(&mut h, "snap_even_newer");
    assert!(newer.contains(&Effect::ForgetCatalog) && work(&newer).is_some(), "a newer sync drops it again");
}

#[test]
fn a_reconnect_past_the_grace_keeps_the_picks_and_a_new_match_starts_over() {
    let mut h = Harness::in_match();
    h.send(moment(300.0, false));
    h.engine.session.picks.chosen = vec!["goliath".into()];
    h.send(Event::Game(Err(SourceError::Timeout)));
    h.after(DISCONNECT_GRACE_S - 0.05);
    assert_eq!(h.engine.session.picks.chosen, ["goliath"], "within the grace");
    let before = h.engine.matches;
    h.now += 0.1;
    h.send(moment(310.05, false));
    assert_eq!(h.engine.matches, before + 1, "the outage outlasted the grace between two ticks");
    assert_eq!(h.engine.session.picks.chosen, ["goliath"], "it is still the same match");

    let before = h.engine.matches;
    h.send(moment(5.0, false));
    let stale = h.send(Event::Capture(before, seen("05-29")));
    assert!(work(&stale).is_none() && h.engine.session.screen.offer.is_none(), "grabbed in the last match");
    assert!(h.engine.session.picks.chosen.is_empty());
    assert!(work(&h.grab(seen("05-29"))).is_some());
}

#[test]
fn a_confirmation_of_aram_ends_with_the_match_it_was_given_for() {
    let aram = |clock: f64| {
        let Event::Game(Ok(mut data)) = moment(clock, false) else { unreachable!("a reading") };
        data["gameData"]["gameMode"] = json!("ARAM");
        Event::Game(Ok(data))
    };
    let mut h = Harness::in_match();
    h.send(Event::Command(Command::ConfirmMayhem(true)));
    h.send(aram(5000.0));
    assert!(h.engine.session.game.is_some(), "confirmed");
    h.send(Event::Game(Err(SourceError::Timeout)));
    h.now += DISCONNECT_GRACE_S + 0.1;
    h.send(aram(5011.0));
    assert!(h.engine.session.game.is_none(), "a reconnect past the grace asks again");
    assert_eq!(h.engine.status(), &Status::Match(crate::game::MatchError::ConfirmMayhem));
}

#[test]
fn a_title_that_resolves_to_nothing_stays_in_its_field() {
    let mut h = Harness::in_match();
    let asked = h.grab(seen("05-29"));
    h.complete(&asked);
    let card = h.card(0);
    let typed = h.send(Event::Command(Command::Correct { card, text: "Nada disso".into() }));
    let effects = h.settle(typed);
    let first = &controls(&effects).expect("updated").cards[0];
    assert_eq!((first.name.as_deref(), first.read.as_deref()), (None, Some("Nada disso")));
}

#[test]
fn a_new_catalog_resolves_the_titles_again() {
    let mut h = Harness::in_match();
    let asked = h.grab(seen("05-29"));
    h.complete(&asked);
    let first = h.correct(TITLES);
    h.settle(first);
    assert_eq!(h.engine.session.screen.titles.len(), 3);
    let effects = h.send(Event::Health(h.engine.backends, Some("snap_newer".into())));
    let cards = &work(&effects).expect("ranked again").offer.as_ref().expect("cards").cards;
    assert!(cards.iter().all(|c| matches!(c, WorkCard::Corrected(_))), "an id may have moved");
}

#[test]
fn a_health_answer_from_the_backend_replaced_is_not_read() {
    let mut h = Harness::in_match();
    let asked = h.grab(seen("05-29"));
    h.complete(&asked);
    let old = h.engine.backends;
    let changed = h.send(Event::Command(Command::BackendChanged));
    h.settle(changed);
    let late = h.send(Event::Health(old, Some("snap_other".into())));
    assert!(!late.contains(&Effect::ForgetCatalog) && work(&late).is_none(), "asked of the old backend");
    let current = h.send(Event::Health(h.engine.backends, Some("snap_other".into())));
    assert!(current.contains(&Effect::ForgetCatalog));
}
