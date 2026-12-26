//! What was picked in a match survives the app, the game's window and the connection.

use super::*;

/// What the app would load: the last thing it was told to save, through its file.
fn saved(effects: &[Effect]) -> Option<Kept> {
    let kept = effects.iter().rev().find_map(|e| if let Effect::Keep(kept) = e { Some(kept) } else { None })?;
    let file = serde_json::to_string(kept).expect("serializable");
    Some(serde_json::from_str(&file).expect("what was saved"))
}

/// The app started again at `now`, with `kept` in its file.
fn restarted(kept: Option<Kept>, now: f64) -> Harness {
    let mut h = Harness::with(Arc::new(Rewritten::items(Box::new(opening))));
    h.engine = Engine::new(Locale::get("pt_br"), None, true).resuming(kept);
    h.now = now;
    h.send(Event::Window(Some(Window { id: 1, focused: true, language: None })));
    h
}

/// The match's reading at `clock`, with the player dead and shown as `character`.
fn shown(character: &str, clock: f64) -> Event {
    let mut data = recorded(&[NEEDLESSLY_LARGE_ROD]);
    data["gameData"]["gameTime"] = json!(clock);
    data["allPlayers"][PLAYER]["isDead"] = json!(true);
    data["allPlayers"][PLAYER]["rawChampionName"] = json!(format!("game_character_displayname_{character}"));
    Event::Game(Ok(data))
}

/// An augment and a build picked with `champion` in a match read at `clock`, and what was saved.
fn picked(champion: &str, clock: f64) -> (Harness, Kept) {
    let mut h = restarted(None, 5000.0);
    h.send(shown(champion, clock));
    let asked = h.grab(shows(Panel::None));
    h.settle(asked);
    let chosen = h.send(add("Goliath"));
    h.settle(chosen);
    let build = vec!["rod_of_ages".into(), "archangel_s_staff".into(), "actualizer".into()];
    h.send(Event::Command(Command::SelectBuild(build)));
    let effects = h.send(Event::Command(Command::Want(Some("actualizer".into()))));
    let kept = saved(&effects).expect("saved with the click");
    (h, kept)
}

#[test]
fn a_restart_in_the_middle_of_a_match_brings_back_what_was_picked() {
    let (before, kept) = picked("LeeSin", 748.0);
    let mut h = restarted(Some(kept), 5020.0);
    let effects = h.send(shown("LeeSin", 766.0));
    assert_eq!(h.engine.session.picks, before.engine.session.picks);
    assert!(saved(&effects).is_none(), "nothing new to save");
    let asked = h.grab(shows(Panel::None));
    let work = work(&asked).expect("analyzed");
    assert_eq!(work.chosen, ["goliath"]);
    assert_eq!(work.selected_core_build.as_ref().map(Vec::len), Some(3));
    h.settle(asked);
    assert_eq!(h.engine.session.picks.wanted.as_deref(), Some("actualizer"));
}

#[test]
fn what_was_picked_does_not_reach_a_later_match() {
    let (_, kept) = picked("LeeSin", 748.0);
    let mut h = restarted(Some(kept), 5020.0);
    let effects = h.send(shown("Jinx", 100.0));
    assert_eq!(h.engine.session.game.as_ref().map(|game| game.alias.as_str()), Some("jinx"));
    assert_eq!(h.engine.session.picks, Picks::default());
    assert!(saved(&effects).is_some(), "it takes the file over");
}

#[test]
fn a_window_the_game_opens_again_keeps_the_picks() {
    let (mut h, _) = picked("LeeSin", 748.0);
    let before = h.engine.session.picks.clone();
    h.send(Event::Window(None));
    assert!(h.engine.session.game.is_none());
    h.send(Event::Window(Some(Window { id: 2, focused: true, language: None })));
    h.now += 1.0;
    h.send(shown("LeeSin", 749.0));
    assert_eq!(h.engine.session.picks, before);
}

#[test]
fn a_restart_while_the_game_shows_another_character_goes_on_with_the_champion() {
    for (champion, character) in [("Neeko", "Jinx"), ("Gnar", "GnarBig"), ("Viego", "Caitlyn")] {
        let (before, kept) = picked(champion, 748.0);
        let mut h = restarted(Some(kept), 5010.0);
        for clock in [758.0, 759.0] {
            h.send(shown(character, clock));
            let game = h.engine.session.game.clone().map(|game| Match { clock: 748.0, ..game });
            assert_eq!(game, before.engine.session.game, "{champion} shown as {character}");
            assert_eq!(h.engine.session.picks, before.engine.session.picks);
        }
    }
}

#[test]
fn a_champion_learned_when_a_change_ends_is_the_one_saved() {
    let mut h = restarted(None, 5000.0);
    h.send(shown("Caitlyn", 748.0));
    let asked = h.grab(shows(Panel::None));
    h.settle(asked);
    let effects = h.send(shown("Viego", 749.0));
    let mut h = restarted(saved(&effects), 5002.0);
    h.send(shown("Caitlyn", 750.0));
    assert_eq!(h.engine.session.game.as_ref().map(|game| game.alias.as_str()), Some("viego"));
}
