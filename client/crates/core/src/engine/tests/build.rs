//! Picking a Core build: the panel follows the click, whatever the backend does.

use super::*;

fn on_offer(panel: &PanelView) -> Vec<Vec<String>> {
    match &panel.body {
        Body::Picker(picker) => picker.builds.iter().map(|build| build.ids.clone()).collect(),
        _ => Vec::new(),
    }
}

/// The items of the build drawn, without the boots of the last slot.
fn track(panel: &PanelView) -> Vec<String> {
    let Body::Track(track) = &panel.body else { panic!("a track: {:?}", panel.body) };
    pieces(&track.slots[..5]).into_iter().map(|(id, _)| id.to_owned()).collect()
}

/// A dead player's open panel, before the first Legendary, with the builds on offer.
fn offered() -> (Harness, Vec<Vec<String>>) {
    let mut h = Harness::with(Arc::new(Rewritten::items(Box::new(opening))));
    h.send(holding(&[NEEDLESSLY_LARGE_ROD], 748.0, true));
    let asked = h.grab(shows(Panel::None));
    let shown = h.settle(asked);
    let builds = on_offer(&build_panel(&shown));
    assert!(builds.len() > 1, "{builds:?}");
    (h, builds)
}

fn select(h: &mut Harness, build: &[String]) -> Vec<Effect> {
    h.send(Event::Command(Command::SelectBuild(build.to_vec())))
}

fn unanswered(h: &mut Harness, asked: &[Effect]) -> Vec<Effect> {
    let revision = work(asked).expect("asked for").revision;
    h.send(Event::Analyzed(revision, Err(AnalysisError::Source(SourceError::Timeout))))
}

#[test]
fn the_panel_follows_a_click_at_once_even_when_the_backend_does_not_answer() {
    let (mut h, builds) = offered();
    let clicked = select(&mut h, &builds[1]);
    let shown = build_panel(&clicked);
    assert_eq!(track(&shown), builds[1], "before any answer");
    assert!(shown.switch_build.is_some());
    unanswered(&mut h, &clicked);

    let back = h.send(Event::Command(Command::SwitchBuild));
    assert_eq!(on_offer(&build_panel(&back)), builds, "the builds are there to pick another");
    assert_eq!(track(&build_panel(&select(&mut h, &builds[0]))), builds[0]);
}

#[test]
fn a_build_let_go_by_mistake_after_a_purchase_can_be_taken_back() {
    let (mut h, builds) = offered();
    let clicked = select(&mut h, &builds[0]);
    h.settle(clicked);
    let bought = h.send(holding(&[6657], 749.0, true));
    let route = track(&build_panel(&h.settle(bought)));

    let released = h.send(Event::Command(Command::SwitchBuild));
    let button = Some("Voltar à build");
    assert_eq!(build_panel(&released).switch_build.as_deref(), button, "at once");
    assert_eq!(build_panel(&h.settle(released)).switch_build.as_deref(), button);
    let restored = h.send(Event::Command(Command::SwitchBuild));
    assert_eq!(work(&restored).expect("asked for").selected_core_build.as_ref(), Some(&builds[0]));
    assert_eq!(track(&build_panel(&h.settle(restored))), route);

    let released = h.send(Event::Command(Command::SwitchBuild));
    h.settle(released);
    // Rod of Ages, Archangel's Staff and Actualizer.
    let finished = h.send(holding(&[6657, 3003, 2522], 750.0, true));
    assert_eq!(build_panel(&h.settle(finished)).switch_build, None, "nothing of it is left to buy");
}
