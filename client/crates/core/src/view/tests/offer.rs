//! The augment offers of ARAM: Mayhem.

use super::{
    super::*,
    moments::{ALL, CARDS, COLLECTOR, COLLECTOR_CARD, COLOSSUS_CARD, GOLIATH_CARD, INFINITY_EDGE, MIND_CARD},
    stage::{Moment, cards},
    worth::Worth,
};
use crate::why::Tone;

fn pt() -> Locale {
    Locale::get("pt_br")
}

fn moment(name: &str) -> Moment {
    ALL.into_iter().find(|(known, _)| *known == name).expect("a situation").1
}

/// Each badge, left to right: its augment, its tag and whether it stands out.
fn badges(view: &View) -> Vec<(&str, &str, bool)> {
    view.badges.iter().map(|badge| (badge.id.as_str(), badge.tag.as_str(), badge.best)).collect()
}

fn effects(view: &View) -> &[Effect] {
    &view.offer.as_ref().expect("cards on screen").effects
}

#[test]
fn a_card_nobody_could_read_may_be_the_best_and_leaves_the_others_without_a_place() {
    let unread = moment("cards_unread");
    let view = unread.view(pt());
    let told = [
        ("shrink_ray", "Melhor das lidas", true),
        ("", "Não li esta carta", false),
        ("courage_of_the_colossus", "Abaixo da melhor", false),
    ];
    assert_eq!(badges(&view), told);

    let reading = Moment { around: Around::default(), ..unread }.view(pt());
    assert_eq!(reading.badges.len(), 2, "still being read: not worth a word");
}

#[test]
fn a_card_rolled_again_takes_only_what_was_about_it() {
    let mut on_screen: Vec<(DesignRect, bool)> = cards(3).into_iter().map(|card| (card, true)).collect();
    on_screen[1].1 = false;
    let around = Around { outdated: true, ..Around::default() };
    let view = Moment { around, ..CARDS }.view_with(&on_screen, pt());
    let told = [("goliath", "Armadilha popular", false), ("mind_to_matter", "Lendo as cartas", false)];
    assert_eq!(badges(&view), told, "no place while the new one is read");
    let compared = view.offer.as_ref().and_then(|offer| offer.table.as_ref()).map(|table| table.rows.len());
    assert_eq!((view.cards.len(), effects(&view).len(), compared), (3, 2, Some(2)));
}

#[test]
fn a_popular_card_that_loses_is_still_the_one_to_take_among_worse_ones() {
    let cards = const { &[Some(GOLIATH_CARD), Some(Worth { trap: true, ..COLLECTOR_CARD }), Some(MIND_CARD)] };
    let view = Moment { cards, ..CARDS }.view(pt());
    assert_eq!(badges(&view)[1], ("upgrade_collector", "Melhor opção", true));
    assert_eq!(view.badges[1].line, "Popular, mas vence menos que a média", "and its line says what it is");
    assert_eq!(badges(&view)[0], ("goliath", "Armadilha popular", false));
}

#[test]
fn an_offer_is_weak_only_when_no_card_helps_and_all_are_among_the_champions_worst() {
    let view = moment("cards_poor").view(pt());
    assert!(view.badges.iter().all(|badge| !badge.best), "{:?}", badges(&view));
    assert!(view.offer.as_ref().is_some_and(|offer| offer.notice.is_some()));

    let cards = const { &[Some(Worth { place: Some(20), ..COLOSSUS_CARD }), Some(GOLIATH_CARD)] };
    let view = Moment { cards, ..CARDS }.view(pt());
    assert!(view.badges[0].best && view.offer.is_some_and(|offer| offer.notice.is_none()), "20th of 106");
}

#[test]
fn two_cards_the_data_cannot_tell_apart_are_both_called_a_tie() {
    let view = moment("cards_tie").view(pt());
    let told = [
        ("soul_siphon", "Quase empate", true),
        ("vulnerability", "Quase empate", false),
        ("mystic_punch", "3ª opção", false),
    ];
    assert_eq!(badges(&view), told);
}

#[test]
fn a_card_that_moves_an_item_ahead_shows_the_build_as_it_becomes() {
    let view = CARDS.view(pt());
    let build = |effect: &Effect| -> Vec<String> {
        let ids = effect.slots.iter().filter(|slot| slot.place != Place::Owned);
        ids.filter_map(|slot| slot.piece.as_ref()).map(|piece| piece.id.clone()).collect()
    };
    let [collector, mind, _] = effects(&view) else { panic!("one for each card") };
    assert_eq!(build(collector)[..2], ["the_collector", "infinity_edge"]);
    assert_eq!(collector.slots[1].coin.as_ref().map(|coin| coin.piece.id.as_str()), Some("upgrade_collector"));
    let gains: Vec<_> = collector.changes.iter().map(|change| (change.value.as_str(), change.tone)).collect();
    assert_eq!(gains, [("+2,9", Tone::Up), ("+0,5", Tone::Up)]);
    assert_eq!(build(mind)[..2], ["infinity_edge", "the_collector"], "the build stays as it is");
}

#[test]
fn no_card_is_said_to_move_what_the_player_or_the_overlay_put_first() {
    let l = pt();
    let texts = |view: &View| effects(view).iter().map(|effect| effect.text.clone()).collect::<Vec<_>>();
    let same = vec![l.t("offer.same_build").to_owned(); 3];
    for wanted in ["the_collector", "bloodthirster"] {
        let lead = Lead { wanted: Some(wanted), replaced: None };
        assert_eq!(texts(&Moment { lead, ..CARDS }.view(l)), same, "the player's {wanted} stays");
    }

    let shop = const { &[Worth { over: Some(0.54), ..INFINITY_EDGE }, COLLECTOR] };
    let mut analysis = Moment { shop, ..CARDS }.analysis(l);
    let held = analysis.items.as_ref().and_then(|items| items.holding("the_collector", &analysis.catalog, l));
    assert!(held.is_some(), "a tie");
    analysis.items = held;
    let on_screen: Vec<(DesignRect, bool)> = cards(3).into_iter().map(|card| (card, true)).collect();
    let view = compose(Some(&analysis), &on_screen, Lead::default(), Around::default(), &[], l);
    assert_eq!(texts(&view), same, "Infinity Edge was first without any card");
}

#[test]
fn a_trio_shows_the_augment_it_still_lacks() {
    let view = CARDS.view(pt());
    let trio = effects(&view)[0].trio.as_ref().expect("two of the three");
    let pieces: Vec<_> = trio.pieces.iter().map(|(piece, held)| (piece.id.as_str(), *held)).collect();
    assert_eq!(pieces, [("upgrade_collector", true), ("big_shot", true), ("soul_siphon", false)]);
    assert!(trio.title.contains("Sifão da Alma") && trio.text.contains("640"), "{} {}", trio.title, trio.text);
}
