use riemann_testdata::{Image, recorded_frame};
use riemann_vision::{
    ARENA, Card, Frame, FrameColor, Layout, Offer, Panel, SAME_TITLE_DISTANCE, Size, inspect, probe, stabilize,
};

#[test]
fn arena_keeps_the_three_recorded_prismatic_items_and_their_descriptions() {
    let image = recorded_frame("arena_prismatic_anvil.png");
    let frame =
        Frame::new(&image.rgb, image.width, image.height, Layout::Rgb, Size::new(1920, 1080), (0, 0)).expect("frame");
    assert!(probe(&frame, ARENA, false));
    let panel = inspect(&frame, ARENA);
    let Panel::Offer(offer) = panel else { panic!("expected item offer, got {panel:?}") };
    assert_eq!(offer.cards.len(), 3);
    for card in offer.cards {
        assert_eq!(card.color, Some(FrameColor::Prismatic));
        assert!(card.description.expect("item stats").height() > card.title.height());
    }
}

const QHD: Size = Size::new(2560, 1440);
/// The Arena fixtures hold the card area at 1440p.
const ORIGIN: (i32, i32) = (592, 240);

fn inspected(image: &Image, client: Size, origin: (i32, i32)) -> Panel {
    let frame = Frame::new(&image.rgb, image.width, image.height, Layout::Rgb, client, origin).expect("frame");
    inspect(&frame, ARENA)
}

/// A frame recorded at 1440p, and what a player at 1080p sees.
fn at_both_sizes(name: &str) -> [Panel; 2] {
    let full = recorded_frame(name);
    let small = inspected(&full.three_quarters(), Size::new(1920, 1080), (ORIGIN.0 / 4 * 3, ORIGIN.1 / 4 * 3));
    [inspected(&full, QHD, ORIGIN), small]
}

fn offer(panel: Panel) -> Offer {
    match panel {
        Panel::Offer(offer) => offer,
        panel => panic!("expected an offer, got {panel:?}"),
    }
}

fn offer_of(image: &Image) -> Offer {
    offer(inspected(image, Size::new(1920, 1080), (0, 0)))
}

fn all_seen(offer: &Offer) -> Vec<Option<Card>> {
    offer.cards.iter().cloned().map(Some).collect()
}

#[test]
fn a_cards_frame_tells_its_rarity() {
    for (name, color) in [("arena_silver.png", FrameColor::Silver), ("arena_gold.png", FrameColor::Gold)] {
        for panel in at_both_sizes(name) {
            let colors: Vec<_> = offer(panel).cards.iter().map(|card| card.color).collect();
            assert_eq!(colors, [Some(color); 3], "{name}");
        }
    }
}

#[test]
fn an_augment_to_give_up_is_told_from_one_to_take() {
    for (name, removal) in [
        ("arena_removal.png", true),
        ("arena_silver.png", false),
        ("arena_gold.png", false),
        ("arena_headings.png", false),
    ] {
        for panel in at_both_sizes(name) {
            assert_eq!(offer(panel).removal(), removal, "{name}");
        }
    }
}

/// Taken from one screen to the next, what was said of a card would be the reverse of right.
#[test]
fn a_card_to_give_up_is_another_than_the_same_one_to_take() {
    let mut image = recorded_frame("arena_removal.png");
    let removal = offer(inspected(&image, QHD, ORIGIN));
    for [red, green, blue] in image.rgb.as_chunks_mut().0 {
        if *red / 2 > (*green).max(*blue) {
            *red = 0;
        }
    }
    let taking = offer(inspected(&image, QHD, ORIGIN));
    assert!(!taking.removal() && taking.cards.iter().zip(&removal.cards).all(|(a, b)| a.title_distance(b) == 0.0));
    let followed = stabilize(Some(&taking), all_seen(&removal), |_| false).expect("every card shows");
    assert_eq!((followed.offer, followed.changed), (removal, vec![]));
}

#[test]
fn a_tooltip_over_every_title_leaves_the_cards_in_sight() {
    for panel in at_both_sizes("arena_tooltip.png") {
        assert_eq!(panel, Panel::Partial(vec![None; 3]));
    }
}

/// The third card is a Shard of Haste in both offers: 10% attack speed in silver, 25% in gold.
#[test]
fn the_same_shard_in_another_rarity_is_read_again() {
    let (silver, gold) = (at_both_sizes("arena_silver.png"), at_both_sizes("arena_gold.png"));
    for (silver, gold) in silver.into_iter().zip(gold) {
        let (silver, gold) = (offer(silver), offer(gold));
        let followed = stabilize(Some(&silver), all_seen(&gold), |_| false).expect("every card shows");
        let shard = silver.cards[2].fingerprint();
        assert_eq!(followed.changed, [shard]);
        assert_eq!(followed.offer.cards[2].fingerprint(), shard);
        let said = |card: &Card| (card.color, card.description.clone());
        assert_eq!(said(&followed.offer.cards[2]), said(&gold.cards[2]), "read from the new card");
        assert_eq!(followed.offer.cards[..2], gold.cards[..2], "two lines that start alike are other titles");
    }
}

#[test]
fn a_card_back_from_under_a_tooltip_is_read_again() {
    let [panel, _] = at_both_sizes("arena_gold.png");
    let first = offer(panel);
    let mut seen = all_seen(&first);
    seen[1] = None;
    let covered = stabilize(Some(&first), seen, |_| false).expect("an offer to follow");
    assert_eq!((covered.offer.key(), covered.changed), (first.key(), vec![]));
    let back = stabilize(Some(&covered.offer), all_seen(&first), |_| false).expect("every card shows");
    assert_eq!((back.offer.key(), back.changed), (first.key(), vec![first.cards[1].fingerprint()]));
    let still = stabilize(Some(&back.offer), all_seen(&first), |_| false).expect("every card shows");
    assert!(still.changed.is_empty(), "once");
}

#[test]
fn a_title_that_moves_one_letter_is_read_again() {
    let mut image = recorded_frame("arena_gold.png");
    let first = offer(inspected(&image, QHD, ORIGIN));
    // The final `z` of the third title, 9 pixels to the right.
    for y in 316..350 {
        let row = |x: usize| (y * image.width + x) * 3;
        let (from, to) = (row(1280)..row(1297), row(1289));
        image.rgb.copy_within(from, to);
    }
    let next = offer(inspected(&image, QHD, ORIGIN));
    let followed = stabilize(Some(&first), all_seen(&next), |_| false).expect("every card shows");
    assert_eq!(followed.offer.key(), first.key());
    assert_eq!(followed.changed, [first.cards[2].fingerprint()]);
}

/// The glow over a card brightens its text by a few levels from one frame to the next.
#[test]
fn a_glow_over_the_cards_keeps_the_offer() {
    let recorded = recorded_frame("arena_prismatic_anvil.png");
    let first = offer_of(&recorded);
    for percent in [80u16, 90, 98, 101, 104, 110, 120, 130] {
        let mut image = recorded_frame("arena_prismatic_anvil.png");
        for value in &mut image.rgb {
            *value = (u16::from(*value) * percent / 100).min(255) as u8;
        }
        let next = stabilize(Some(&first), all_seen(&offer_of(&image)), |_| false).expect("every card shows");
        assert_eq!(next.offer.key(), first.key(), "{percent}% of the brightness");
    }
    let [_, second, third] = first.cards.as_slice() else { panic!("three cards") };
    assert!(second.title_distance(third) > SAME_TITLE_DISTANCE * 1.5, "two titles stay apart");
}

/// No Arena frame of another size was recorded: these are the recorded ones resized, and where
/// the game puts its panel in a client of that size.
#[test]
fn an_arena_offer_is_found_in_a_client_of_another_size_or_shape() {
    for (name, removal) in [("arena_gold.png", false), ("arena_headings.png", false), ("arena_removal.png", true)] {
        let recorded = recorded_frame(name);
        let measured = offer(inspected(&recorded, QHD, ORIGIN));
        for (width, height) in [(1280, 720), (1024, 768), (3840, 2160)] {
            let client = Size::new(width, height);
            let cards = riemann_vision::card_region(ARENA, client).expect("cards");
            let image = recorded.resized(cards.width().unsigned_abs() as usize, cards.height().unsigned_abs() as usize);
            let seen = offer(inspected(&image, client, (cards.left, cards.top)));
            assert_eq!(seen.removal(), removal, "{name} at {width} x {height}");
            for (card, measured) in seen.cards.iter().zip(&measured.cards) {
                assert!(card.color.is_none_or(|color| Some(color) == measured.color), "{name} at {width} x {height}");
                let (body, title) = (card.description.as_ref().expect("a description"), &card.title);
                assert!((63..=84).contains(&title.height()), "{name} at {width} x {height}");
                assert!(body.height() > title.height(), "{name} at {width} x {height}");
            }
        }
    }
}
