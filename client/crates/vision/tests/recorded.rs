//! The detector on frames recorded in real matches (`crates/testdata/recorded`, see its
//! README). The expected values (`fixtures/python_panels.json`) were produced on the same files
//! by the detector of the former Python client, so this crate keeps its verdicts.

use riemann_vision::{
    Blocked, Card, Frame, FrameColor, Layout, MAYHEM, MAYHEM_THREE, Offer, Panel, Rect, SAME_TITLE_DISTANCE, Size,
    band_region, card_region, inspect, ocr_input, probe, scaled, stabilize,
};

use riemann_testdata::{Image, recorded_frame as load};

const QHD: Size = Size::new(2560, 1440);
/// The Mayhem fixtures hold the card area of both Mayhem profiles at 1440p.
const MAYHEM_ORIGIN: (i32, i32) = (328, 256);

fn mayhem(name: &str) -> (Image, Panel) {
    let image = load(&format!("mayhem_{name}.png"));
    let frame = Frame::new(&image.rgb, image.width, image.height, Layout::Rgb, QHD, MAYHEM_ORIGIN).expect("sized");
    let panel = inspect(&frame, MAYHEM);
    (image, panel)
}

fn offer(panel: Panel) -> Offer {
    match panel {
        Panel::Offer(offer) => offer,
        other => panic!("expected an offer, got {other:?}"),
    }
}

#[derive(serde::Deserialize)]
struct Expected {
    blocked: String,
    kind: Option<String>,
    bounds: Vec<[i32; 4]>,
    lit: Vec<usize>,
}

fn expected(name: &str) -> Expected {
    let all: std::collections::HashMap<String, Expected> =
        serde_json::from_str(include_str!("fixtures/python_panels.json")).expect("valid JSON");
    all.into_iter().find(|(key, _)| key == name).map(|(_, v)| v).expect("recorded")
}

fn all_seen(offer: Offer) -> Vec<Option<Card>> {
    offer.cards.into_iter().map(Some).collect()
}

fn partial(panel: Panel) -> Vec<Option<Card>> {
    match panel {
        Panel::Partial(cards) => cards,
        other => panic!("expected some of the cards, got {other:?}"),
    }
}

/// The lit pixels of each title's last line, the only one the Python client looked at.
fn lit(offer: &Offer) -> Vec<usize> {
    offer
        .cards
        .iter()
        .map(|card| {
            let mask = card.mask();
            (mask.height() - 52..mask.height())
                .flat_map(|y| (0..mask.width()).map(move |x| (x, y)))
                .filter(|(x, y)| mask.get(*x, *y))
                .count()
        })
        .collect()
}

#[test]
fn recorded_mayhem_frames_match_the_python_detector() {
    for name in ["05-29", "08-48", "08-51", "13-45", "silver", "entrance", "entrance_settled"] {
        let (image, panel) = mayhem(name);
        let want = expected(&format!("mayhem_{name}"));

        // The band the probe grabs passes on every recorded panel, the reveal frame included.
        let band = band_region(MAYHEM, QHD).expect("profiles");
        let area = card_region(MAYHEM, QHD).expect("profiles");
        assert_eq!(area, Rect::new(328, 256, 2236, 964));
        let strip: Vec<u8> = ((band.top - area.top)..(band.bottom - area.top))
            .flat_map(|y| {
                let row = y as usize * image.width;
                let from = (row + (band.left - area.left) as usize) * 3;
                let to = (row + (band.right - area.left) as usize) * 3;
                image.rgb[from..to].to_vec()
            })
            .collect();
        let band_frame =
            Frame::new(&strip, band.width() as usize, band.height() as usize, Layout::Rgb, QHD, (band.left, band.top))
                .expect("sized");
        assert!(probe(&band_frame, MAYHEM, false), "{name}: probe");

        match want.kind.as_deref() {
            None => {
                assert_eq!(want.blocked, "Incomplete selection panel");
                assert_eq!(panel, Panel::Partial(vec![None; 3]), "{name}");
            }
            Some(kind) => {
                assert_eq!(kind, "augment", "{name}");
                let offer = offer(panel);
                let bounds: Vec<[i32; 4]> = offer
                    .cards
                    .iter()
                    .map(|c| [c.bounds.left, c.bounds.top, c.bounds.right, c.bounds.bottom])
                    .collect();
                assert_eq!(bounds, want.bounds, "{name}: bounds");
                let expected_bounds: Vec<Rect> = MAYHEM_THREE.iter().map(|r| scaled(*r, QHD)).collect();
                assert_eq!(offer.cards.iter().map(|c| c.bounds).collect::<Vec<_>>(), expected_bounds);
                assert_eq!(lit(&offer), want.lit, "{name}: title signature differs from Python");
            }
        }
    }
}

#[test]
fn screen_capture_layout_reads_the_same_panel() {
    // Capture hands RGBA (alpha ignored); the recorded frames are RGB.
    for name in ["13-45", "entrance"] {
        let image = load(&format!("mayhem_{name}.png"));
        let rgb = Frame::new(&image.rgb, image.width, image.height, Layout::Rgb, QHD, MAYHEM_ORIGIN).expect("sized");
        let rgba: Vec<u8> = image.rgb.as_chunks::<3>().0.iter().flat_map(|&[r, g, b]| [r, g, b, 0xAB]).collect();
        let frame = Frame::new(&rgba, image.width, image.height, Layout::Rgba, QHD, MAYHEM_ORIGIN).expect("sized");
        assert_eq!(inspect(&frame, MAYHEM), inspect(&rgb, MAYHEM), "{name}");
        assert_eq!(probe(&frame, MAYHEM, false), probe(&rgb, MAYHEM, false), "{name}");
    }
}

#[test]
fn hostile_sizes_are_refused_not_panicked_on() {
    let huge = Frame::new(&[], usize::MAX / 2, 3, Layout::Rgba, QHD, (0, 0));
    assert!(matches!(huge, Err(riemann_vision::FrameError::Overflow { .. })));
    let pixels = [0u8; 4 * 4 * 3];
    let far = Frame::new(&pixels, 4, 4, Layout::Rgb, QHD, (i32::MIN, i32::MAX)).expect("sized");
    assert_eq!(inspect(&far, MAYHEM), Panel::None);
    assert!(!probe(&far, MAYHEM, true));
    assert_eq!(inspect(&far, &[&[]]), Panel::Blocked(Blocked::UnsupportedLayout));
    // A window of no size, or of more than any screen: the cards are looked for nowhere, or anywhere.
    for (width, height) in [(0, 0), (1, 1), (u32::MAX, 1), (1, u32::MAX), (u32::MAX, u32::MAX)] {
        let client = Size::new(width, height);
        let frame = Frame::new(&pixels, 4, 4, Layout::Rgb, client, (0, 0)).expect("sized");
        let none = if client.is_supported() { Panel::None } else { Panel::Blocked(Blocked::UnsupportedLayout) };
        assert_eq!(inspect(&frame, MAYHEM), none, "{client:?}");
        assert!(!probe(&frame, MAYHEM, true), "{client:?}");
        assert!(card_region(MAYHEM, client).is_some(), "{client:?}");
    }
}

#[test]
fn flicker_keeps_the_offer_and_a_reroll_replaces_one_card() {
    let first = offer(mayhem("13-45").1);
    let other = offer(mayhem("silver").1);

    for old in &first.cards {
        for new in &other.cards {
            assert!(old.title_distance(new) > SAME_TITLE_DISTANCE * 1.5);
        }
    }
    // The reveal sweep and the settled frame of one offer are the same titles.
    let sweep = offer(mayhem("entrance").1);
    let settled = offer(mayhem("entrance_settled").1);
    let follow = |refresh: &[u64]| {
        let followed = stabilize(Some(&sweep), all_seen(settled.clone()), |card| refresh.contains(&card));
        followed.expect("every card shows").offer
    };
    assert_eq!(follow(&[]).key(), sweep.key(), "flicker must not change the offer");

    // A card still unresolved takes the newer crop but keeps its identity.
    let refreshed = follow(&[sweep.cards[2].fingerprint()]);
    assert_eq!(refreshed.key(), sweep.key());
    assert_eq!(refreshed.cards[2].title, settled.cards[2].title);
    assert_eq!(refreshed.cards[0].title, sweep.cards[0].title);

    // Reroll: card 3 shows another title at the same place.
    let mut rerolled = first.clone();
    rerolled.cards[2] = other.cards[2].clone();
    rerolled.cards[2].bounds = first.cards[2].bounds;
    let next = stabilize(Some(&first), all_seen(rerolled), |_| false).expect("every card shows").offer;
    assert_eq!(next.key().fingerprints[..2], first.key().fingerprints[..2]);
    assert_ne!(next.key().fingerprints[2], first.key().fingerprints[2]);
}

#[test]
fn a_title_first_seen_under_the_reveal_light_is_the_same_card_once_it_settles() {
    let revealed = offer(mayhem("sweep").1);
    let settled = offer(mayhem("sweep_settled").1);
    let followed = stabilize(Some(&revealed), all_seen(settled), |_| false).expect("every card shows");
    assert_eq!(followed.offer.key(), revealed.key());
    assert!(followed.changed.is_empty());
}

#[test]
fn a_reroll_on_its_way_hides_its_own_card_and_no_other() {
    let first = offer(mayhem("two_lines").1);
    let moving = partial(mayhem("two_lines_reroll").1);
    assert_eq!(moving.iter().map(Option::is_some).collect::<Vec<_>>(), [true, true, false]);
    let followed = stabilize(Some(&first), moving.clone(), |_| false).expect("an offer to follow");
    assert_eq!(followed.offer.key(), first.key());
    assert!(followed.changed.is_empty());
    assert_eq!(stabilize(None, moving, |_| false), None, "an offer starts with every card in sight");
}

#[test]
fn a_tooltip_over_every_title_leaves_the_cards_in_sight() {
    let (full, panel) = mayhem("tooltip");
    assert_eq!(panel, Panel::Partial(vec![None; 3]));
    let small = full.three_quarters();
    let origin = (MAYHEM_ORIGIN.0 / 4 * 3, MAYHEM_ORIGIN.1 / 4 * 3);
    assert_eq!(inspected(&small, Size::new(1920, 1080), origin, MAYHEM), Panel::Partial(vec![None; 3]));

    // One card's shape alone may be scenery.
    let mut one = full;
    for card in &MAYHEM_THREE[1..] {
        paint(&mut one, MAYHEM_ORIGIN, scaled(*card, QHD), [0; 3]);
    }
    assert_eq!(inspected(&one, QHD, MAYHEM_ORIGIN, MAYHEM), Panel::Blocked(Blocked::Incomplete));
}

/// Paints `rect` (client pixels) of a frame recorded from `origin`.
fn paint(image: &mut Image, origin: (i32, i32), rect: Rect, rgb: [u8; 3]) {
    for y in rect.top..rect.bottom {
        for x in rect.left..rect.right {
            let at = ((y - origin.1) as usize * image.width + (x - origin.0) as usize) * 3;
            image.rgb[at..at + 3].copy_from_slice(&rgb);
        }
    }
}

fn inspected(image: &Image, client: Size, origin: (i32, i32), profiles: &[riemann_vision::Profile]) -> Panel {
    let frame = Frame::new(&image.rgb, image.width, image.height, Layout::Rgb, client, origin).expect("sized");
    inspect(&frame, profiles)
}

#[test]
fn a_bright_line_over_a_title_hides_it_unless_it_falls_in_the_hover_margin() {
    let (image, panel) = mayhem("13-45");
    let card = offer(panel).cards[1].bounds;
    // The title crop at 1440p (4 client pixels per reference pixel); 3 reference pixels of margin.
    let (left, top, bottom) = (card.left + 36, card.top + 280, card.top + 364);
    let line_at = |x: i32| {
        let mut image = image.clone();
        paint(&mut image, MAYHEM_ORIGIN, Rect::new(x, top, x + 1, bottom), [255; 3]);
        inspected(&image, QHD, MAYHEM_ORIGIN, MAYHEM)
    };
    assert!(matches!(line_at(left + 11), Panel::Offer(_)), "a hovered card's frame starts there");
    let seen: Vec<bool> = partial(line_at(left + 12)).iter().map(Option::is_some).collect();
    assert_eq!(seen, [true, false, true]);
}

/// Paints the two sides of a square item frame where the card's art sits.
fn paint_item_frame(image: &mut Image, card: Rect) {
    let center = (card.left + card.right).div_euclid(2);
    for x in [center - 18, center + 17] {
        paint(image, MAYHEM_ORIGIN, scaled(Rect::new(x, card.top + 32, x + 1, card.top + 59), QHD), [255; 3]);
    }
}

#[test]
fn two_square_item_frames_make_an_item_choice_whatever_else_is_on_screen() {
    let (image, _) = mayhem("13-45");
    let mut one = image.clone();
    paint_item_frame(&mut one, MAYHEM_THREE[0]);
    assert!(matches!(inspected(&one, QHD, MAYHEM_ORIGIN, MAYHEM), Panel::Offer(_)), "one frame");

    let mut choice = one.clone();
    paint_item_frame(&mut choice, MAYHEM_THREE[1]);
    assert_eq!(inspected(&choice, QHD, MAYHEM_ORIGIN, MAYHEM), Panel::Blocked(Blocked::ItemSelection));

    let mut two_cards = choice.clone();
    paint(&mut two_cards, MAYHEM_ORIGIN, scaled(MAYHEM_THREE[2], QHD), [0; 3]);
    assert_eq!(inspected(&two_cards, QHD, MAYHEM_ORIGIN, MAYHEM), Panel::Blocked(Blocked::ItemSelection), "two cards");

    let first = MAYHEM_THREE[0];
    let title = Rect::new(first.left + 9, first.top + 84, first.right - 9, first.top + 85);
    paint(&mut choice, MAYHEM_ORIGIN, scaled(title, QHD), [255; 3]);
    assert_eq!(
        inspected(&choice, QHD, MAYHEM_ORIGIN, MAYHEM),
        Panel::Blocked(Blocked::ItemSelection),
        "a covered title"
    );
}

#[test]
fn a_mayhem_frame_tells_its_rarity_or_nothing_under_a_glow() {
    use FrameColor::{Gold, Prismatic, Silver};
    for (name, colors) in [
        ("05-29", [Some(Gold); 3]),
        ("08-48", [Some(Gold), Some(Gold), None]),
        ("13-45", [None, Some(Gold), Some(Gold)]),
        ("silver", [Some(Silver); 3]),
        ("entrance_settled", [Some(Prismatic); 3]),
    ] {
        let seen: Vec<_> = offer(mayhem(name).1).cards.iter().map(|card| card.color).collect();
        assert_eq!(seen, colors, "{name}");
    }
}

/// A recorded card area as a client of another size would show it: resized, and where the game
/// puts its selection panel in that client.
fn mayhem_in(recorded: &Image, client: Size) -> Panel {
    let cards = card_region(MAYHEM, client).expect("cards");
    let image = recorded.resized(cards.width().unsigned_abs() as usize, cards.height().unsigned_abs() as usize);
    let origin = (cards.left, cards.top);
    let frame = Frame::new(&image.rgb, image.width, image.height, Layout::Rgb, client, origin).expect("sized");
    inspect(&frame, MAYHEM)
}

/// How much of a title's crop is text to a reader: of every crop by the same factor.
fn ink(card: &Card) -> f64 {
    let text = ocr_input(&card.title).pixels().iter().filter(|pixel| **pixel == 0).count();
    text as f64 / (card.title.width() * card.title.height()) as f64
}

/// No frame of another size was recorded: these are the recorded ones resized, which tells that
/// nothing in the detector depends on the two sizes it was measured at, not what the game draws.
#[test]
fn a_client_of_another_size_or_shape_shows_the_same_cards_with_text_as_large_as_measured() {
    // The smallest windows of the game, where the text is thinnest, for every frame.
    let small = [(1280, 720), (1024, 768)];
    let others = [(1600, 900), (1920, 1200), (3840, 2160)];
    for (name, clients) in
        [("05-29", &[small.as_slice(), &others].concat()[..]), ("silver", &small), ("two_lines", &small)]
    {
        let recorded = load(&format!("mayhem_{name}.png"));
        let measured = offer(mayhem(name).1);
        for &(width, height) in clients {
            let seen = offer(mayhem_in(&recorded, Size::new(width, height)));
            assert_eq!(seen.cards.len(), measured.cards.len(), "{name} at {width} x {height}");
            for (card, measured) in seen.cards.iter().zip(&measured.cards) {
                // A frame blurred by the resizing may say nothing, never another rarity.
                assert!(card.color.is_none_or(|color| Some(color) == measured.color), "{name} at {width} x {height}");
                let rows = card.title.height();
                assert!((63..=84).contains(&rows), "{rows} rows at {width} x {height}: between 1080p and 1440p");
                // Thinner strokes are what an OCR misreads: at 720p a title would keep 0.8 of them.
                let heavier = ink(card) / ink(measured);
                assert!((0.85..1.3).contains(&heavier), "{name} at {width} x {height}: {heavier:.2} of the ink");
            }
        }
    }
}

/// What tells a card from another holds in the smallest window: a title under the light of its
/// reveal is the same card once it settles, and the titles of another offer are other cards.
/// The thinner text may ask for one more reading of it, which is not checked here.
#[test]
fn the_smallest_client_follows_an_offer_as_a_measured_one_does() {
    let seen = |name: &str| offer(mayhem_in(&load(&format!("mayhem_{name}.png")), Size::new(1280, 720)));
    let (first, other) = (seen("13-45"), seen("silver"));
    for old in &first.cards {
        for new in &other.cards {
            assert!(old.title_distance(new) > SAME_TITLE_DISTANCE * 1.5);
        }
    }
    for (revealed, settled) in [("sweep", "sweep_settled"), ("entrance", "entrance_settled")] {
        let (first, next) = (seen(revealed), seen(settled));
        let followed = stabilize(Some(&first), all_seen(next), |_| false).expect("every card shows");
        assert_eq!(followed.offer.key(), first.key(), "{revealed}");
    }
}

#[test]
fn the_same_pixels_further_from_the_left_edge_are_the_same_cards() {
    let image = load("mayhem_05-29.png");
    let measured = offer(mayhem("05-29").1);
    for (width, shift) in [(3440, 440), (2304, -128), (1920, -320)] {
        let origin = (MAYHEM_ORIGIN.0 + shift, MAYHEM_ORIGIN.1);
        let client = Size::new(width, 1440);
        let frame = Frame::new(&image.rgb, image.width, image.height, Layout::Rgb, client, origin).expect("sized");
        let seen = offer(inspect(&frame, MAYHEM));
        for (card, measured) in seen.cards.iter().zip(&measured.cards) {
            assert_eq!((card.mask(), card.bounds), (measured.mask(), measured.bounds.offset(shift, 0)), "{width} wide");
        }
    }
}
