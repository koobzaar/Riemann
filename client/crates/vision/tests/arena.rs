use riemann_testdata::recorded_frame;
use riemann_vision::{ARENA, Frame, FrameColor, Layout, Panel, Size, inspect, probe};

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
        let details = card.details.expect("item stats");
        assert_eq!(details.color, Some(FrameColor::Prismatic));
        assert!(details.description.height() > card.title.height());
    }
}

fn offer_of(image: &riemann_testdata::Image) -> riemann_vision::Offer {
    let frame =
        Frame::new(&image.rgb, image.width, image.height, Layout::Rgb, Size::new(1920, 1080), (0, 0)).expect("frame");
    match inspect(&frame, ARENA) {
        Panel::Offer(offer) => offer,
        panel => panic!("expected an offer, got {panel:?}"),
    }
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
        let next = riemann_vision::stabilize(Some(&first), offer_of(&image), &[]);
        assert_eq!(next.key(), first.key(), "{percent}% of the brightness");
    }
    let [_, second, third] = first.cards.as_slice() else { panic!("three cards") };
    assert!(second.title_distance(third) > 0.6, "two titles stay apart");
}
