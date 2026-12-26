use super::*;
use crate::{
    arena::{Phase, hud},
    source::TitleReader,
    view::{Body, DesignPoint, DesignRect, Main, Track},
};
use riemann_vision::{ARENA, Gray, Rect};
use std::{collections::VecDeque, sync::Mutex};

const CLIENT: Size = Size::new(1920, 1080);

pub(super) fn lobby(gold: f64) -> Value {
    let example: Value =
        serde_json::from_str(include_str!("../../../tests/fixtures/arena_request.json")).expect("fixture");
    let players=example["players"].as_array().expect("players").iter().enumerate().map(|(i,p)|
        json!({"summonerName":format!("player#{i}"),"championName":p["champion"],"level":p["level"],"team":p["team"],"items":[]})
    ).collect::<Vec<_>>();
    json!({"gameData":{"gameMode":"CHERRY","gameTime":120,"mapNumber":30},
        "activePlayer":{"summonerName":"player#0","currentGold":gold,"level":6,
        "championStats":{"maxHealth":1330,"attackSpeed":1.1,"attackDamage":105,"armor":61,"magicResist":45}},
        "allPlayers":players})
}

fn modal() -> Capture {
    let image = recorded_frame("arena_prismatic_anvil.png");
    let frame = Frame::new(&image.rgb, image.width, image.height, Layout::Rgb, CLIENT, (0, 0)).expect("sized");
    Capture::Arena { client: CLIENT, panel: inspect(&frame, ARENA), hud: Arc::new(hud::observe(&frame, &frame)) }
}

fn frame_cards(frame: &Capture) -> Vec<Rect> {
    match frame {
        Capture::Arena { panel: Panel::Offer(offer), .. } => offer.cards.iter().map(|c| c.bounds).collect(),
        _ => panic!("an Arena offer"),
    }
}

fn track(panel: &PanelView) -> &Track {
    let Body::Track(track) = &panel.body else { panic!("the shop: {:?}", panel.body) };
    track
}

struct Readings(Mutex<VecDeque<&'static str>>);

impl TitleReader for Readings {
    fn read(&self, _: &Gray) -> Result<String, SourceError> {
        Ok(self.0.lock().expect("unpoisoned").pop_front().expect("no repeated OCR on stable frames").to_owned())
    }
}

fn harness(backend: &Arc<Recorded>, titles: [&'static str; 3]) -> Harness {
    let mut h = Harness::with(backend.clone());
    h.send(Event::Command(Command::Locale(Locale::get("pt_br"))));
    let reads =
        VecDeque::from(["RODADA 2", "100 100 100 85 85 85", titles[0], "80 40% 300", titles[1], "", titles[2], ""]);
    h.analyzer.reader = Arc::new(Readings(Mutex::new(reads)));
    let events = h.send(Event::Game(Ok(lobby(1050.0))));
    assert_eq!(rate(&events), Some(CaptureRate::Idle(GameMode::Arena)));
    h
}

#[test]
fn arena_opens_for_shopping_and_folds_for_combat_without_undoing_manual_toggles() {
    let mut h = Harness::with(Arc::new(Recorded::default()));
    let phase = |name: &str| {
        let mut data = lobby(1050.0);
        data["gameData"]["phase"] = json!(name);
        Event::Game(Ok(data))
    };
    h.send(phase("shopping"));
    assert!(!h.engine.session.minimized);
    h.send(Event::Command(Command::TogglePanel));
    h.send(phase("shopping"));
    assert!(h.engine.session.minimized, "keep the player's choice");
    h.send(Event::Command(Command::TogglePanel));
    h.send(phase("combat"));
    assert!(h.engine.session.minimized, "fold as combat starts");
    h.send(phase("shopping"));
    assert!(!h.engine.session.minimized, "a new shop opens the panel again");
}

#[test]
fn a_recorded_anvil_is_ranked_by_arena_alone_with_a_badge_over_each_card() {
    let backend = Arc::new(Recorded::default());
    let mut h = harness(&backend, ["Promessa Empírea", "Fenda Dimensional", "Manto da Noite Estrelada"]);
    let frame = modal();
    let effects = h.grab(frame.clone());
    let result = h.settle(effects);
    let view = rendered(&result).expect("Arena view");
    let ranked =
        [("empyrean_promise", "2ª opção"), ("reality_fracture", "Melhor opção"), ("cloak_of_starry_night", "3ª opção")];
    assert_eq!(tags(&result), ranked);
    let best = view.badges.iter().find(|badge| badge.best).expect("a best card");
    assert_eq!((best.id.as_str(), best.card), ("reality_fracture", DesignRect::of(frame_cards(&frame)[1], CLIENT)));
    let offer = view.offer.as_ref().expect("the cards compared");
    let estimates: Vec<&str> =
        offer.table.as_ref().expect("a table").rows.iter().map(|row| row.values[0].0.as_str()).collect();
    assert_eq!(estimates, ["−0,2", "+0,5", "−0,8"], "in the order of the cards");
    assert!(offer.notice.is_none() && view.panel.is_none());
    assert!(work(&h.grab(frame)).is_none());
    assert!(work(&h.send(Event::Game(Ok(lobby(1050.0))))).is_none());
    let requests = backend.requests();
    let [r] = requests.as_slice() else {
        panic!("one request");
    };
    assert_eq!(r["players"].as_array().expect("lobby").len(), 18);
    assert_eq!(r["next_team"], "sentinel");
    assert_eq!(r["team_health"]["raptor"], 85);
    assert_eq!(r["offer"][0]["description"], "80 40% 300");
    assert_eq!(r["offer"][0]["rarity"], "prismatic");
    assert!(r.get("item_pool").is_none() && !r.to_string().contains("player#"));
    let effects = h.send(reading(&[NEEDLESSLY_LARGE_ROD]));
    assert_eq!(rate(&effects), Some(CaptureRate::Idle(GameMode::AramMayhem)));
    assert!(h.engine.session.screen.offer.is_none());
    assert!(h.engine.session.game.as_ref().expect("match").arena.is_none());
}

#[test]
fn a_shop_round_shows_the_item_to_save_for_the_winning_build_and_boots() {
    let backend = Arc::new(Recorded::default());
    let mut h = harness(&backend, ["Promessa Empírea", "Fenda Dimensional", "Manto da Noite Estrelada"]);
    let effects = h.grab(modal());
    h.settle(effects);
    let effects = h.grab(Capture::Seen { client: CLIENT, panel: Panel::None });
    let effects = h.settle(effects);
    let view = rendered(&effects).expect("the shop view");
    assert!(view.badges.is_empty() && view.offer.is_none() && view.cards.is_empty());
    let panel = build_panel(&effects);
    let shop = track(&panel);
    // 1050 gold buys no legendary: the panel names the one to save for, and the boots apart.
    let Main::Buy(hero) = &shop.main else { panic!("the item to save for: {:?}", shop.main) };
    assert!(hero.slot.piece.as_ref().is_some_and(|piece| piece.id == "trinity_force" && piece.icon.is_some()));
    let gold = hero.gold.as_ref().map(|gold| gold.text.as_str());
    assert_eq!((hero.value.as_str(), gold, hero.slot.ring), ("+5,6", Some("faltam 1.450 de ouro"), Some(42)));
    assert!(hero.reason.contains("62% de top 4 em 4.221 partidas"), "{}", hero.reason);
    let build = [
        ("trinity_force", Place::Next),
        ("black_cleaver", Place::Later),
        ("chempunk_chainsword", Place::Later),
        ("plated_steelcaps", Place::Later),
    ];
    assert_eq!(pieces(&shop.slots), build, "the winning build, with its boots last");
    assert!(shop.record.as_ref().is_some_and(|record| record.contains("95 partidas")), "{:?}", shop.record);
    assert!(shop.boots[0].detail.contains("54% de top 4"), "{:?}", shop.boots);
    let explained: Vec<&str> = panel.why.iter().map(|card| card.piece.id.as_str()).collect();
    assert_eq!(explained, ["trinity_force", "plated_steelcaps"]);
    let next = panel.against.as_ref().expect("the next team");
    assert!(next.sure == "65% de chance" && next.foes.iter().any(|foe| foe.piece.name == "Tristana"), "{next:?}");
}

#[test]
fn purchases_and_selections_are_separate_and_survive_the_next_poll() {
    let backend = Arc::new(Recorded::default());
    let mut h = harness(&backend, ["Armor Shard +18", "Health Shard +100", "Attack Damage Shard +9"]);
    h.send(Event::Game(Ok(lobby(300.0))));
    let effects = h.grab(modal());
    h.settle(effects);
    h.send(Event::Press(DesignPoint { x: 520.0, y: 350.0 }));
    let effects = h.grab(Capture::Seen { client: CLIENT, panel: Panel::None });
    h.settle(effects);
    h.send(Event::Game(Ok(lobby(300.0))));
    let req = h.engine.session.game.as_ref().and_then(|g| g.arena.as_ref()).expect("Arena");
    assert_eq!(req.history.purchased_anvils, 1);
    assert_eq!(req.history.shard_count, 1);
    assert_eq!(req.history.shard_stats["armor"], 18.0);
    assert_eq!(req.phase, Phase::Preparation);
    assert!(req.offer.is_none());
    assert_eq!(req.team_health["sentinel"], 85);
}

#[test]
fn only_a_confirmed_card_consumes_a_slot_and_manual_corrections_keep_the_level() {
    let backend = Arc::new(Recorded::default());
    let mut h = harness(&backend, ["ADAPt", "Gamba Anvil", "Matryoshka"]);
    let effects = h.grab(modal());
    h.settle(effects);
    h.send(Event::Press(DesignPoint { x: 520.0, y: 350.0 }));
    assert!(h.engine.session.picks.chosen.is_empty());
    let effects = h.grab(Capture::Seen { client: CLIENT, panel: Panel::None });
    h.settle(effects);
    assert_eq!(h.engine.session.picks.chosen, ["adapt"]);
    h.send(Event::Command(Command::RemoveAugment("adapt".into())));
    let effects = h.send(add("Matriosca +2"));
    let req = work(&effects).and_then(|w| w.game.arena.as_ref()).expect("corrected Arena request");
    assert_eq!(req.augments["nesting_doll"], 2);
    assert!(!req.augments.contains_key("adapt"));
    h.send(reading(&[]));
    assert!(h.engine.session.picks.chosen.is_empty());
}

#[test]
fn a_card_offered_at_its_second_level_is_one_that_the_player_holds() {
    let backend = Arc::new(Recorded { level: Some(2), ..Recorded::default() });
    let mut h = harness(&backend, ["ADAPt", "Gamba Anvil", "Matryoshka"]);
    let effects = h.grab(modal());
    let effects = h.settle(effects);
    assert_eq!(rendered(&effects).expect("ranked again").badges.len(), 3);
    let held: Vec<_> = backend.requests().iter().map(|request| request["augments"].clone()).collect();
    assert_eq!(held, [json!({}), json!({ "adapt": 1 })]);
}

/// The three augments of a recorded removal, at 1080p.
fn removal() -> Capture {
    let image = recorded_frame("arena_removal.png").three_quarters();
    let Capture::Arena { hud, .. } = modal() else { panic!("an Arena capture") };
    let frame = Frame::new(&image.rgb, image.width, image.height, Layout::Rgb, CLIENT, (444, 180)).expect("sized");
    Capture::Arena { client: CLIENT, panel: inspect(&frame, ARENA), hud }
}

#[test]
fn the_augment_given_up_is_the_one_that_costs_the_least_and_is_no_longer_held() {
    let backend = Arc::new(Recorded::default());
    let mut h = harness(&backend, ["Golpes Velozes", "Canhão de Vidro", "Zelote"]);
    let effects = h.grab(removal());
    let effects = h.settle(effects);
    let told = [("lightning_strikes", "3ª opção"), ("glass_cannon", "2ª opção"), ("zealot", "Tire este")];
    assert_eq!(tags(&effects), told);
    assert!(backend.requests().iter().all(|request| request["removal"] == true));
    assert_eq!(h.engine.session.picks.chosen, ["glass_cannon", "lightning_strikes", "zealot"], "the cards tell so");
    h.send(Event::Press(DesignPoint { x: 1300.0, y: 350.0 }));
    let effects = h.grab(Capture::Seen { client: CLIENT, panel: Panel::None });
    h.settle(effects);
    assert_eq!(h.engine.session.picks.chosen, ["glass_cannon", "lightning_strikes"]);
    let last = backend.requests().pop().expect("the shop");
    assert_eq!((last.get("removal"), &last["augments"]), (None, &json!({ "glass_cannon": 1, "lightning_strikes": 1 })));
}

#[test]
fn the_weaker_cards_are_worth_a_reroll_first_only_from_one_point_on() {
    let notice = |gain| {
        let backend = Arc::new(Recorded { reroll_others: Some(gain), ..Recorded::default() });
        let mut h = harness(&backend, ["Promessa Empírea", "Fenda Dimensional", "Manto da Noite Estrelada"]);
        let effects = h.grab(modal());
        let result = h.settle(effects);
        rendered(&result).and_then(|view| view.offer.as_ref()).expect("the cards compared").notice.clone()
    };
    assert_eq!(notice(0.9), None);
    let told = notice(1.4).expect("worth a line");
    assert!(told.title.contains("outras duas") && told.text.contains("1,4"), "{told:?}");
}

/// The recorded modal after `edit` touched its pixels, under the same standings.
fn edited(edit: impl Fn(&mut riemann_testdata::Image)) -> Capture {
    let mut image = recorded_frame("arena_prismatic_anvil.png");
    let Capture::Arena { hud, .. } = modal() else { panic!("an Arena capture") };
    edit(&mut image);
    let frame = Frame::new(&image.rgb, image.width, image.height, Layout::Rgb, CLIENT, (0, 0)).expect("sized");
    Capture::Arena { client: CLIENT, panel: inspect(&frame, ARENA), hud }
}

fn ranked() -> (Arc<Recorded>, Harness) {
    let backend = Arc::new(Recorded::default());
    let mut h = harness(&backend, ["Promessa Empírea", "Fenda Dimensional", "Manto da Noite Estrelada"]);
    let effects = h.grab(modal());
    let effects = h.settle(effects);
    assert_eq!(rendered(&effects).expect("ranked").badges.len(), 3);
    (backend, h)
}

#[test]
fn a_glow_over_the_cards_draws_and_asks_nothing() {
    let (backend, mut h) = ranked();
    for step in 1..=4u16 {
        h.now += 0.125;
        let effects = h.grab(edited(|image| {
            for value in &mut image.rgb {
                *value = (u16::from(*value) * (100 + step) / 100).min(255) as u8;
            }
        }));
        assert!(rendered(&effects).is_none() && work(&effects).is_none(), "glow step {step}");
    }
    assert_eq!(backend.requests().len(), 1);
}

/// What the title reader answers from now on, in order.
fn reads_next(h: &mut Harness, texts: &[&'static str]) {
    h.analyzer.reader = Arc::new(Readings(Mutex::new(texts.iter().copied().collect())));
}

/// Rerolled, it could be another shard with the same title.
#[test]
fn a_card_back_from_under_a_tooltip_is_read_again_behind_the_badges() {
    let (backend, mut h) = ranked();
    let frame = modal();
    h.grab(covered());
    let effects = h.grab(frame.clone());
    assert!(rendered(&effects).is_none() && work(&effects).is_none(), "the badges hold");
    reads_next(&mut h, &["Fenda Dimensional", "95"]);
    h.now += UNREADABLE_RETRY_S;
    let effects = h.grab(frame);
    let effects = h.settle(effects);
    assert!(rendered(&effects).is_none_or(|view| view.badges.len() == 3));
    let offers: Vec<_> = backend.requests().iter().map(|request| request["offer"].clone()).collect();
    assert_eq!(offers.len(), 2);
    assert_eq!(offers[1][1]["description"], "95");
    assert_eq!((&offers[1][0], &offers[1][2]), (&offers[0][0], &offers[0][2]), "the others are not read again");
}

#[test]
fn a_heading_over_a_name_is_not_sent_with_it() {
    let backend = Arc::new(Recorded::default());
    let read = ["Grande Azar: Pacto Nefasto", "Missão: Chapeleiro Maluco", "R' Subiu de nível: Laser Orbital"];
    let mut h = harness(&backend, read);
    let effects = h.grab(modal());
    h.settle(effects);
    let requests = backend.requests();
    let offer = requests[0]["offer"].as_array().expect("three cards");
    let sent: Vec<_> = offer.iter().map(|card| card["title"].as_str().expect("a title")).collect();
    assert_eq!(sent, ["Pacto Nefasto", "Missão: Chapeleiro Maluco", "Laser Orbital"]);
}

#[test]
fn a_card_read_again_to_no_avail_stays_what_it_was() {
    let (backend, mut h) = ranked();
    let frame = modal();
    h.grab(covered());
    h.grab(frame.clone());
    reads_next(&mut h, &["?", ""]);
    h.now += UNREADABLE_RETRY_S;
    let effects = h.grab(frame);
    let effects = h.settle(effects);
    assert!(rendered(&effects).is_none(), "the badges hold");
    let requests = backend.requests();
    assert_eq!(requests.last().expect("asked")["offer"], requests[0]["offer"]);
}

#[test]
fn an_answer_that_knows_less_of_the_cards_waits_a_moment_for_a_better_one() {
    let (_, mut h) = ranked();
    let frame = modal();
    let mut cleared = None;
    for step in 1..=8 {
        h.now += 0.5;
        let mut effects = h.grab(frame.clone());
        if work(&effects).is_none() {
            effects = h.send(Event::Game(Ok(lobby(1050.0 + f64::from(step)))));
        }
        let asked = work(&effects).expect("the gold changed").clone();
        // Once it said nothing of the cards, they are read again.
        reads_next(&mut h, &["x"; 6]);
        let mut analysis = h.analyzer.run(&asked).expect("analyzed");
        let decision = &mut analysis.arena.as_mut().expect("Arena").decision;
        decision.kind = Some(crate::arena::Kind::Unreadable);
        decision.ranked.clear();
        let effects = h.send(Event::Analyzed(asked.revision, Ok(Box::new(analysis))));
        if rendered(&effects).is_some_and(|view| view.badges.iter().all(|badge| badge.id.is_empty())) {
            cleared.get_or_insert(step);
        }
    }
    // First spoiled at step 1; the grace is 2 s, four steps later.
    assert_eq!(cleared, Some(5));
}

#[test]
fn a_purchase_and_a_new_phase_keep_the_badges_until_the_next_ranking() {
    let (_, mut h) = ranked();
    let mut fighting = lobby(300.0);
    fighting["gameData"]["phase"] = json!("combat");
    for change in [lobby(300.0), fighting] {
        let effects = h.send(Event::Game(Ok(change)));
        assert!(work(&effects).is_some());
        assert!(rendered(&effects).is_none_or(|view| view.offer.is_some() && view.badges.len() == 3));
    }
}

#[test]
fn the_panel_is_back_as_an_offer_closes_and_the_same_one_comes_back_with_its_badges() {
    let backend = Arc::new(Recorded::default());
    let mut h = harness(&backend, ["ADAPt", "Gamba Anvil", "Matryoshka"]);
    let frame = modal();
    let effects = h.grab(frame.clone());
    h.settle(effects);

    let effects = h.grab(gone());
    let view = rendered(&effects).expect("redrawn");
    assert!(view.panel.is_some() && view.badges.is_empty());
    let effects = h.grab(frame.clone());
    let view = rendered(&effects).expect("redrawn");
    assert!(view.offer.is_some() && view.badges.len() == 3);
    let cards = &work(&effects).expect("ranked again").offer.as_ref().expect("cards").cards;
    assert!(cards.iter().all(|card| matches!(card, WorkCard::Changed(..))), "read again behind them: {cards:?}");
    reads_next(&mut h, &["ADAPt", "80 40% 300", "Gamba Anvil", "", "Matryoshka", ""]);
    h.settle(effects);

    h.send(Event::Press(SECOND_CARD));
    let effects = h.grab(gone());
    h.settle(effects);
    assert_eq!(h.engine.session.picks.chosen.len(), 1);
    let effects = h.grab(frame);
    assert!(rendered(&effects).is_none_or(|view| view.badges.is_empty()), "one was picked: this is another offer");
}

/// Two shards with one title may differ in their numbers alone.
#[test]
fn a_title_of_the_last_offer_in_the_next_one_is_read_anew_and_has_no_badge_before_that() {
    for pick in [false, true] {
        let backend = Arc::new(Recorded::default());
        let mut h = harness(&backend, ["ADAPt", "Gamba Anvil", "Matryoshka"]);
        let effects = h.grab(modal());
        h.settle(effects);
        if pick {
            h.send(Event::Press(SECOND_CARD));
        }
        h.grab(gone());
        assert_eq!(h.engine.session.picks.chosen.len(), usize::from(pick));
        let effects = h.grab(rerolled());
        assert!(rendered(&effects).is_none_or(|view| view.badges.is_empty()), "picked: {pick}");
        h.now += 1.0;
        let effects = if work(&effects).is_some() { effects } else { h.grab(rerolled()) };
        let cards = &work(&effects).expect("ranked").offer.as_ref().expect("cards").cards;
        assert!(cards.iter().all(|card| matches!(card, WorkCard::Unread(_))), "picked: {pick}, {cards:?}");
    }
}

#[test]
fn standings_that_change_during_an_analysis_do_not_drop_it() {
    let backend = Arc::new(Recorded::default());
    let mut h = harness(&backend, ["Promessa Empírea", "Fenda Dimensional", "Manto da Noite Estrelada"]);
    let asked = h.grab(modal());
    let Capture::Arena { client, panel, hud } = modal() else { panic!("an Arena capture") };
    let mut other = (*hud).clone();
    other.teams.clear();
    other.round = None;
    let effects = h.grab(Capture::Arena { client, panel, hud: Arc::new(other) });
    assert!(work(&effects).is_none(), "the running analysis goes on");
    let effects = h.complete(&asked);
    assert_eq!(rendered(&effects).expect("ranked").badges.len(), 3);
    assert!(work(&effects).is_some(), "then the new standings are read");
    h.settle(effects);
    assert_eq!(backend.requests().len(), 1, "they say nothing new: the same state is not asked twice");
}

const SECOND_CARD: DesignPoint = DesignPoint { x: 960.0, y: 350.0 };

fn gone() -> Capture {
    Capture::Seen { client: CLIENT, panel: Panel::None }
}

/// The second card with a white block over its title, as a tooltip or a hover leaves it.
fn covered() -> Capture {
    let capture = edited(|image| {
        for y in 410..460 {
            for x in 820..1100 {
                let at = (y * image.width + x) * 3;
                image.rgb[at..at + 3].fill(255);
            }
        }
    });
    let Capture::Arena { panel: Panel::Partial(cards), .. } = &capture else { panic!("a covered card: {capture:?}") };
    assert_eq!(cards.iter().map(Option::is_some).collect::<Vec<_>>(), [true, false, true]);
    capture
}

/// The second card rerolled into one titled as the third.
fn rerolled() -> Capture {
    edited(|image| {
        for y in 410..456 {
            for x in 820..1100 {
                let (to, from) = ((y * image.width + x) * 3, (y * image.width + x + 354) * 3);
                image.rgb.copy_within(from..from + 3, to);
            }
        }
    })
}

#[test]
fn a_covered_card_keeps_every_badge_and_its_press_is_the_pick() {
    let backend = Arc::new(Recorded::default());
    let mut h = harness(&backend, ["ADAPt", "Gamba Anvil", "Matryoshka"]);
    let effects = h.grab(modal());
    let effects = h.settle(effects);
    let names: Vec<String> = rendered(&effects).expect("ranked").badges.iter().map(|b| b.id.clone()).collect();
    let hovered = covered();
    for _ in 0..40 {
        h.now += 0.125;
        let effects = h.grab(hovered.clone());
        assert!(rendered(&effects).is_none() && work(&effects).is_none(), "a hover changes nothing");
    }
    h.send(Event::Press(SECOND_CARD));
    h.now += 5.0;
    h.grab(hovered);
    h.grab(gone());
    assert_eq!(h.engine.session.picks.chosen.len(), 1, "{names:?}");
    assert_ne!(h.engine.session.picks.chosen, ["adapt"]);
}

#[test]
fn a_reroll_drops_only_the_badge_of_the_card_replaced() {
    let (_, mut h) = ranked();
    h.send(Event::Press(SECOND_CARD));
    let effects = h.grab(rerolled());
    let left = [("empyrean_promise", "2ª opção"), ("cloak_of_starry_night", "3ª opção")];
    assert_eq!(tags(&effects), left, "the others keep their places");
    reads_next(&mut h, &["Fenda Dimensional", ""]);
    let effects = h.settle(effects);
    let view = rendered(&effects).expect("ranked again");
    assert!(view.badges.len() == 3 && view.badges.iter().any(|badge| badge.best));
    h.grab(gone());
    assert!(h.engine.session.picks.chosen.is_empty(), "the card pressed was replaced");
}

#[test]
fn the_cards_of_the_crafting_round_are_no_offer_that_could_not_be_read() {
    let backend = Arc::new(Recorded::default());
    let read =
        ["Aprimoramentos de nível", "Recebe um espaço de Aprimoramento", "Recebe uma Bigorna de Atributo Prismática"];
    let mut h = harness(&backend, read);
    let mut effects = h.grab(modal());
    for _ in 0..8 {
        let settled = h.settle(effects);
        let quiet = |view: &View| view.badges.is_empty() && view.offer.is_none();
        assert!(rendered(&settled).is_none_or(quiet));
        assert!(controls(&settled).is_none_or(|controls| controls.cards.is_empty()));
        h.now += 1.0;
        effects = h.grab(modal());
    }
    assert_eq!(backend.requests().len(), 1, "nothing is read again");
}

/// The cards still move when they are first read, and with the missing one the best could be another.
#[test]
fn a_card_that_is_not_read_is_read_again_before_the_others_are_scored_without_it() {
    let backend = Arc::new(Recorded::default());
    let mut h = harness(&backend, ["Promessa Empírea", "?", "Manto da Noite Estrelada"]);
    let effects = h.grab(modal());
    let effects = h.settle(effects);
    assert!(rendered(&effects).is_none_or(|view| view.badges.is_empty()));
    let mut again = |text, wait| {
        reads_next(&mut h, &[text, ""]);
        h.now += wait;
        let effects = h.grab(modal());
        h.settle(effects)
    };
    let read = [("empyrean_promise", "Melhor das lidas"), ("cloak_of_starry_night", "Abaixo da melhor")];
    assert_eq!(tags(&again("?", UNREADABLE_RETRY_S)), read);
    assert_eq!(rendered(&again("Fenda Dimensional", 2.0 * UNREADABLE_RETRY_S)).expect("ranked").badges.len(), 3);
}

#[test]
fn a_press_before_the_ranking_still_counts() {
    let backend = Arc::new(Recorded::default());
    let mut h = harness(&backend, ["ADAPt", "Gamba Anvil", "Matryoshka"]);
    let effects = h.grab(modal());
    assert!(rendered(&effects).is_some_and(|view| view.cards.len() == 3), "presses are watched at once");
    h.send(Event::Press(DesignPoint { x: 520.0, y: 350.0 }));
    h.settle(effects);
    h.grab(gone());
    assert_eq!(h.engine.session.picks.chosen, ["adapt"]);
}

#[test]
fn a_name_shared_with_an_item_is_not_held_as_an_augment_before_its_ranking() {
    for (id, held) in [("multitool", false), ("heavy_hitter", true)] {
        let backend = Arc::new(Recorded::default());
        let mut h = harness(&backend, ["ADAPt", "?", "Matryoshka"]);
        let effects = h.grab(modal());
        h.settle(effects);
        let card = h.card(1);
        h.engine.session.screen.titles.insert(card, (id.into(), id.into()));
        h.send(Event::Press(SECOND_CARD));
        h.grab(gone());
        assert_eq!(h.engine.session.picks.chosen.contains(&id.to_owned()), held, "{id}");
    }
}

/// The scoreboard with a tooltip over its lower half: the player's row and an opponent's.
fn scoreboard(hovering: bool) -> Capture {
    let image = recorded_frame("arena_board_tooltip.png");
    let client = Size::new(2560, 1440);
    let frame = Frame::new(&image.rgb, image.width, image.height, Layout::Rgb, client, (800, 412)).expect("sized");
    let board = crate::arena::board::observe(&frame, hovering.then_some((923, 608))).expect("a scoreboard");
    assert_eq!(board.rows.len(), 2);
    Capture::Board { client: CLIENT, board: Some(Arc::new(board)) }
}

fn reads(h: &mut Harness, texts: &[&'static str]) {
    let standings = ["RODADA 2", "100 100 100 85 85 85"];
    h.analyzer.reader = Arc::new(Readings(Mutex::new(standings.into_iter().chain(texts.iter().copied()).collect())));
}

#[test]
fn the_scoreboard_replaces_the_followed_augments_and_tells_the_opponents() {
    let (backend, mut h) = ranked();
    // Nesting Doll was swapped away since; the anvil settles an icon that three augments share.
    for pick in ["Bigorna de Aposta", "Matriosca +2"] {
        let effects = h.send(add(pick));
        h.settle(effects);
    }
    reads(&mut h, &["Xin Zhao", "Porradeiro", "Kai'Sa"]);
    let effects = h.grab(scoreboard(true));
    let view = rendered(&effects).expect("redrawn");
    assert!(view.badges.is_empty() && view.cards.len() == 3, "nothing is drawn over the scoreboard, nor moves");
    let effects = h.settle(effects);
    let requests = backend.requests();
    let last = requests.last().expect("asked");
    assert_eq!(
        last["augments"],
        json!({"tank_engine": 2, "gamba_anvil": 1, "spirit_link": 3, "heavy_hitter": 1}),
        "the one swapped away is gone"
    );
    assert_eq!(last["offer"].as_array().map(Vec::len), Some(3), "the offer behind is kept");
    let seen = json!({"nesting_doll": 3, "contract_killer": 2, "erosion": 1});
    assert_eq!(last["players"][3]["augments"], seen, "an icon still shared is not guessed");
    assert!(last["players"][0].get("augments").is_none() && last["players"][4].get("augments").is_none());
    assert_eq!(h.engine.session.picks.chosen, ["gamba_anvil", "heavy_hitter", "spirit_link", "tank_engine"]);
    assert!(rendered(&effects).is_none(), "it is still over the cards");

    for _ in 0..40 {
        h.now += 0.125;
        let effects = h.grab(Capture::Board { client: CLIENT, board: None });
        assert!(rendered(&effects).is_none() && work(&effects).is_none(), "held while it is open");
    }
    let effects = h.grab(modal());
    assert_eq!(rendered(&effects).expect("back on the cards").badges.len(), 3);
    assert!(work(&effects).is_none());
    // The next polls keep what was seen.
    let effects = h.send(Event::Game(Ok(lobby(300.0))));
    h.settle(effects);
    assert_eq!(backend.requests().last().expect("asked")["players"][3]["augments"], seen);

    let closed = h.grab(gone());
    let panel = build_panel(&closed);
    let foes = &panel.against.as_ref().expect("the next team").foes;
    let known: Vec<&str> =
        foes.iter().map(|foe| foe.detail.as_str()).filter(|told| *told != "augments ainda não vistos").collect();
    assert!(known.len() == 1 && known[0].contains("ADAPte-se / EscapaDdA / Aprimorar Coletora"), "{known:?}");
    let held = track(&panel).held.as_ref().expect("the player's own");
    assert!(held.pieces.len() == 4 && held.note.is_none(), "{held:?}");
}

#[test]
fn an_icon_nothing_settles_is_shown_with_its_names_and_never_sent() {
    let (backend, mut h) = ranked();
    reads(&mut h, &["Xin Zhao", "Kai'Sa"]);
    let effects = h.grab(scoreboard(false));
    h.settle(effects);
    assert_eq!(backend.requests().last().expect("asked")["augments"], json!({"tank_engine": 2, "spirit_link": 3}));
    let closed = h.grab(gone());
    let panel = build_panel(&closed);
    let held = track(&panel).held.as_ref().expect("the player's own");
    assert!(held.note.is_some() && held.pieces.len() == 4, "{held:?}");
    assert!(held.pieces.iter().any(|(piece, _)| piece.name.contains("Porradeiro / Iluminando!")), "{held:?}");
}

#[test]
fn a_press_on_the_scoreboard_picks_nothing() {
    for (board, picked) in [(true, 0), (false, 1)] {
        let backend = Arc::new(Recorded::default());
        let mut h = harness(&backend, ["ADAPt", "Gamba Anvil", "Matryoshka"]);
        let effects = h.grab(modal());
        h.settle(effects);
        if board {
            h.grab(Capture::Board { client: CLIENT, board: None });
        }
        h.send(Event::Press(SECOND_CARD));
        h.grab(gone());
        assert_eq!(h.engine.session.picks.chosen.len(), picked);
    }
}

#[test]
fn the_scoreboard_decides_over_a_press_and_is_read_again_when_reopened() {
    let backend = Arc::new(Recorded::default());
    let mut h = harness(&backend, ["ADAPt", "Gamba Anvil", "Matryoshka"]);
    let effects = h.grab(modal());
    h.settle(effects);
    h.send(Event::Press(DesignPoint { x: 520.0, y: 350.0 }));
    reads(&mut h, &["Xin Zhao", "Porradeiro", "Kai'Sa"]);
    let effects = h.grab(scoreboard(true));
    h.settle(effects);
    let held = ["heavy_hitter", "spirit_link", "tank_engine"];
    let effects = h.grab(gone());
    h.settle(effects);
    assert_eq!(h.engine.session.picks.chosen, held, "the press is not counted on top");
    let effects = h.send(add("Matriosca"));
    h.settle(effects);
    reads(&mut h, &["Xin Zhao", "Porradeiro", "Kai'Sa"]);
    let effects = h.grab(scoreboard(true));
    h.settle(effects);
    assert_eq!(h.engine.session.picks.chosen, held, "the same scoreboard corrects the list again");
}

#[test]
fn the_augments_and_purchases_of_an_arena_match_survive_a_restart() {
    let backend = Arc::new(Recorded::default());
    let mut h = harness(&backend, ["Promessa Empírea", "Fenda Dimensional", "Manto da Noite Estrelada"]);
    let request = |h: &mut Harness| h.engine.session.game.as_mut().and_then(|g| g.arena.take()).expect("Arena");
    let mut before = request(&mut h);
    before.augments.insert("adapt".into(), 3);
    (before.history.purchased_anvils, before.history.shard_count) = (4, 2);
    let (augments, history) = (before.augments.clone(), before.history.clone());
    h.engine.session.game.as_mut().expect("the match").arena = Some(before);
    let kept = h.after(0.1).into_iter().find_map(|e| if let Effect::Keep(kept) = e { Some(*kept) } else { None });

    let mut restarted = Harness::with(backend);
    restarted.engine = Engine::new(Locale::get("pt_br"), None, true).resuming(kept);
    restarted.now = h.now;
    restarted.send(Event::Game(Ok(lobby(1050.0))));
    let after = request(&mut restarted);
    assert_eq!((after.augments, after.history), (augments, history));
}
