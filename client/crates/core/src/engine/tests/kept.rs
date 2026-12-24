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

/// An augment and a build picked in a match read at `clock`, and what was saved of them.
fn picked(clock: f64) -> (Harness, Kept) {
    let mut h = restarted(None, 5000.0);
    h.send(holding(&[NEEDLESSLY_LARGE_ROD], clock, true));
    let asked = h.grab(shows(Panel::None));
    h.settle(asked);
    let chosen = h.send(Event::Command(Command::Chosen(vec!["Goliath".into()])));
    h.settle(chosen);
    let build = vec!["rod_of_ages".into(), "archangel_s_staff".into(), "actualizer".into()];
    h.send(Event::Command(Command::SelectBuild(build)));
    let effects = h.send(Event::Command(Command::Want(Some("actualizer".into()))));
    let kept = saved(&effects).expect("saved with the click");
    (h, kept)
}

#[test]
fn a_restart_in_the_middle_of_a_match_brings_back_what_was_picked() {
    let (before, kept) = picked(748.0);
    let mut h = restarted(Some(kept), 5020.0);
    let effects = h.send(holding(&[NEEDLESSLY_LARGE_ROD], 766.0, true));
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
fn what_was_picked_does_not_reach_another_match() {
    let (_, kept) = picked(748.0);
    let other_champion = {
        let mut data = recorded(&[NEEDLESSLY_LARGE_ROD]);
        data["gameData"]["gameTime"] = json!(766.0);
        data["allPlayers"][PLAYER]["rawChampionName"] = json!("game_character_displayname_Jinx");
        Event::Game(Ok(data))
    };
    for (what, first) in
        [("a later match", holding(&[NEEDLESSLY_LARGE_ROD], 100.0, false)), ("another champion", other_champion)]
    {
        let mut h = restarted(Some(kept.clone()), 5020.0);
        let effects = h.send(first);
        assert_eq!(h.engine.session.picks, Picks::default(), "{what}");
        assert!(saved(&effects).is_some(), "{what} takes the file over");
    }
}

#[test]
fn a_window_the_game_opens_again_keeps_the_picks() {
    let (mut h, _) = picked(748.0);
    let before = h.engine.session.picks.clone();
    h.send(Event::Window(None));
    assert!(h.engine.session.game.is_none());
    h.send(Event::Window(Some(Window { id: 2, focused: true, language: None })));
    h.now += 1.0;
    h.send(holding(&[NEEDLESSLY_LARGE_ROD], 749.0, true));
    assert_eq!(h.engine.session.picks, before);
}

#[test]
fn neeko_is_still_neeko_when_the_app_restarts_during_a_disguise() {
    let as_champion = |name: &str, clock: f64| {
        let mut data = recorded(&[NEEDLESSLY_LARGE_ROD]);
        data["gameData"]["gameTime"] = json!(clock);
        data["allPlayers"][PLAYER]["rawChampionName"] = json!(format!("game_character_displayname_{name}"));
        Event::Game(Ok(data))
    };
    let mut h = restarted(None, 5000.0);
    let kept = saved(&h.send(as_champion("Neeko", 748.0)));
    let mut h = restarted(kept, 5010.0);
    h.send(as_champion("Jinx", 758.0));
    assert_eq!(h.engine.session.game.as_ref().map(|game| game.alias.as_str()), Some("neeko"));
}
