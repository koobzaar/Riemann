//! Mayhem picks, learned from the card pressed as the panel closes.
use super::*;
use crate::view::DesignPoint;

fn press(h: &mut Harness, position: usize) {
    let offer = h.engine.session.screen.offer.as_ref().expect("an offer");
    let card = DesignRect::of(offer.cards[position].bounds, QHD);
    h.send(Event::Press(DesignPoint { x: (card.left + card.right) / 2.0, y: (card.top + card.bottom) / 2.0 }));
}

/// The middle of a card, or a spot between the cards and the Build panel.
fn point(h: &mut Harness, position: Option<usize>) {
    let offer = h.engine.session.screen.offer.as_ref().expect("an offer");
    let card = position.map(|position| DesignRect::of(offer.cards[position].bounds, QHD));
    let middle =
        |card: DesignRect| DesignPoint { x: (card.left + card.right) / 2.0, y: (card.top + card.bottom) / 2.0 };
    h.send(Event::Point(Some(card.map_or(DesignPoint { x: 960.0, y: 800.0 }, middle))));
}

fn closes(h: &mut Harness) -> Vec<Effect> {
    h.now += 0.5;
    h.grab(shows(Panel::None))
}

fn chosen(h: &Harness) -> &[String] {
    &h.engine.session.picks.chosen
}

#[test]
fn the_card_pressed_as_the_panel_closes_joins_the_picks() {
    let mut h = ranked();
    press(&mut h, 1);
    assert!(chosen(&h).is_empty(), "the panel is still up");
    let effects = closes(&mut h);
    assert_eq!(controls(&effects).expect("updated").chosen[0].piece.name, TITLES[1]);
    assert_eq!(work(&effects).expect("ranked with it").chosen, ["apex_inventor"]);
}

#[test]
fn a_press_that_leaves_the_cards_up_or_misses_them_picks_nothing() {
    let mut h = ranked();
    press(&mut h, 1);
    h.now += 2.1;
    h.grab(seen("05-29"));
    closes(&mut h);
    assert!(chosen(&h).is_empty(), "the cards stayed after it");

    let mut h = ranked();
    h.send(Event::Press(DesignPoint { x: 960.0, y: 800.0 }));
    closes(&mut h);
    assert!(chosen(&h).is_empty(), "a reroll button");
}

#[test]
fn where_the_game_hides_the_clicks_the_card_under_the_cursor_as_the_panel_closes_is_picked() {
    let mut h = ranked();
    point(&mut h, Some(0));
    point(&mut h, Some(1));
    h.now += 30.0;
    h.grab(seen("05-29"));
    point(&mut h, None);
    closes(&mut h);
    assert_eq!(chosen(&h), ["apex_inventor"], "the cursor left it just now, after a long look");

    let mut h = ranked();
    point(&mut h, Some(1));
    point(&mut h, None);
    h.now += 1.0;
    closes(&mut h);
    assert!(chosen(&h).is_empty(), "it was only passed over");

    let mut h = ranked();
    point(&mut h, Some(1));
    h.send(Event::Point(None));
    closes(&mut h);
    assert!(chosen(&h).is_empty(), "the game shows the clicks after all, and there was none");
}

/// The game sweeps a light over the card picked while the others fade.
#[test]
fn the_closing_animation_does_not_pass_for_a_reroll() {
    let mut h = ranked();
    let (Panel::Offer(mut offer), Panel::Offer(other)) = (panel("05-29"), panel("08-48")) else { panic!("two offers") };
    press(&mut h, 1);
    h.grab(shows(Panel::Partial(vec![None, Some(other.cards[1].clone()), None])));
    closes(&mut h);
    assert_eq!(chosen(&h), ["apex_inventor"]);

    let mut h = ranked();
    press(&mut h, 1);
    offer.cards[1] = other.cards[1].clone();
    h.grab(shows(Panel::Offer(offer)));
    closes(&mut h);
    assert!(chosen(&h).is_empty(), "rerolled: every card is readable again");
}

#[test]
fn an_augment_on_offer_again_was_not_picked() {
    let mut h = ranked();
    press(&mut h, 1);
    let effects = closes(&mut h);
    h.settle(effects);
    assert_eq!(chosen(&h), ["apex_inventor"], "the scoreboard hid the cards right after a press the game did not take");
    let effects = h.grab(seen("05-29"));
    assert!(work(&effects).expect("ranked without it").chosen.is_empty());
    assert_eq!(rendered(&effects).expect("redrawn").badges.len(), 3);
    h.settle(effects);

    // Another card was rerolled meanwhile, so the offer is a new one until its titles are read.
    press(&mut h, 1);
    let effects = closes(&mut h);
    h.settle(effects);
    let (Panel::Offer(mut offer), Panel::Offer(other)) = (panel("05-29"), panel("08-48")) else { panic!("two offers") };
    offer.cards[2] = other.cards[2].clone();
    let asked = h.grab(shows(Panel::Offer(offer)));
    h.complete(&asked);
    assert_eq!(chosen(&h), ["apex_inventor"]);
    let card = h.card(1);
    let asked = h.send(Event::Command(Command::Correct { card, text: TITLES[1].into() }));
    let effects = h.complete(&asked);
    assert!(work(&effects).expect("ranked without it").chosen.is_empty());
}

#[test]
fn picks_the_player_typed_stand() {
    let mut h = ranked();
    press(&mut h, 1);
    let effects = closes(&mut h);
    h.settle(effects);
    let typed = h.send(add(TITLES[1]));
    h.settle(typed);
    h.grab(seen("05-29"));
    assert_eq!(chosen(&h), ["apex_inventor"]);
}

/// Four by level, and the one more a season of the mode gives: a level past the last, a card of
/// an event.
#[test]
fn a_match_takes_five_picks_and_none_twice() {
    let four = ["Goliath", "Dual Wield", "Donation", "Firefox"];
    let held = ["goliath", "dual_wield", "donation", "firefox"];
    for (typed, held, room) in [
        (vec!["Goliath", TITLES[1]], ["goliath", "apex_inventor"].to_vec(), true),
        (four.to_vec(), [&held[..], &["apex_inventor"]].concat(), false),
        ([&four[..], &["Eureka"]].concat(), [&held[..], &["eureka"]].concat(), false),
    ] {
        let mut h = ranked();
        for text in typed {
            let effects = h.send(add(text));
            h.settle(effects);
        }
        press(&mut h, 1);
        closes(&mut h);
        assert_eq!(chosen(&h), held);
        assert_eq!(h.window.as_ref().map(|controls| controls.room), Some(room), "room for one more");
    }
}

/// The backend keeps its statistics by when an augment was taken only up to the fourth, and
/// refuses a later one.
#[test]
fn the_offer_of_a_fifth_augment_is_ranked_as_the_fourth_was() {
    let backend = Arc::new(Recorded::default());
    let mut h = Harness::with(Arc::clone(&backend) as Arc<dyn crate::source::Backend>);
    h.send(reading(&[NEEDLESSLY_LARGE_ROD, HEXTECH_GUNBLADE]));
    let mut h = ranked_in(h);
    let mut effects = Vec::new();
    for text in ["Goliath", "Dual Wield", "Donation", "Firefox"] {
        let typed = h.send(add(text));
        effects = h.settle(typed);
    }
    assert_eq!(chosen(&h).len(), 4);
    assert_eq!(rendered(&effects).expect("ranked with the four").badges.len(), 3);
    let offers = backend.offers.lock().expect("unpoisoned");
    let last = offers.last().expect("a ranking asked for");
    assert_eq!((last["slot_index"].as_u64(), last["chosen_augments"].as_array().map(Vec::len)), (Some(4), Some(4)));
}

/// A stat anvil shows its stat shards on cards like an augment's.
#[test]
fn the_shards_of_a_stat_anvil_are_read_once_and_are_no_augment_to_name_or_to_pick() {
    fn shards(mapping: &mut crate::api::LiveMapping) {
        mapping.shard_names.insert("might".into(), [("pt_br".to_owned(), "Fragmento de Poder".to_owned())].into());
    }
    let backend = Arc::new(Rewritten { mapping: shards, ..Rewritten::items(Box::new(|_| None)) });
    let mut h = Harness::with(backend);
    let reader = Arc::new(Reader { text: "Fragmento de Poder".into(), ..Reader::default() });
    h.analyzer.reader = Arc::clone(&reader) as Arc<dyn crate::source::TitleReader>;
    h.send(reading(&[NEEDLESSLY_LARGE_ROD, HEXTECH_GUNBLADE]));
    let first = h.grab(seen("05-29"));
    h.settle(first);
    assert_eq!(h.engine.status(), Status::Offer(crate::analysis::OfferStatus::NoAugments));
    for _ in 0..=GIVE_UP_AFTER {
        let later = h.after(60.0);
        let again = h.settle(later);
        assert!(rendered(&again).is_none_or(|view| view.badges.is_empty()));
    }
    assert_eq!(reader.reads(), 3, "each card once");
    assert!(asked(&h).is_empty(), "nothing for the player to name");
    let cards = h.engine.session.screen.offer.as_ref().expect("an offer").cards.clone();
    let known = cards.iter().map(|card| h.engine.session.screen.work(card));
    assert!(known.into_iter().all(|card| card == WorkCard::Shard("Fragmento de Poder".into())));

    press(&mut h, 1);
    closes(&mut h);
    assert!(chosen(&h).is_empty(), "a shard is no augment held");
}

#[test]
fn a_picked_weapon_of_destiny_binds_to_the_legendary_held() {
    let mut h = ranked();
    let asked = h.send(reading(&[HEXTECH_GUNBLADE]));
    h.settle(asked);
    let card = h.card(1);
    h.engine.session.screen.titles.insert(card, ("weapon_of_destiny".into(), "Arma do Destino".into()));
    press(&mut h, 1);
    let effects = closes(&mut h);
    let work = work(&effects).expect("ranked with it");
    assert_eq!(work.binding, Some(locked("hextech_gunblade".into())));
}

/// The Build panel and the side cards are laid out around them.
#[test]
fn every_card_on_offer_is_in_the_view_with_a_badge_or_without() {
    let mut h = Harness::in_match();
    let effects = h.grab(seen("05-29"));
    let Panel::Offer(offer) = panel("05-29") else { panic!("an offer") };
    let cards: Vec<_> = offer.cards.iter().map(|card| DesignRect::of(card.bounds, QHD)).collect();
    let view = rendered(&effects).expect("told at once");
    assert!(view.badges.is_empty() && view.cards == cards);

    let mut h = ranked();
    let Panel::Offer(other) = panel("08-48") else { panic!("an offer") };
    let mut rerolled = offer.clone();
    rerolled.cards[2] = other.cards[2].clone();
    let effects = h.grab(shows(Panel::Offer(rerolled)));
    let view = rendered(&effects).expect("redrawn");
    assert!(view.badges.len() == 2 && view.cards == cards);
}
