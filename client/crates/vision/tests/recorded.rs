//! The detector on frames recorded in real matches (`crates/testdata/recorded`, see its
//! README). The expected values (`fixtures/python_panels.json`) were produced on the same files
//! by the detector of the former Python client, so this crate keeps its verdicts.

use riemann_vision::{
    Blocked, Frame, Layout, MAYHEM, MAYHEM_THREE, Offer, Panel, Rect, Size, band_region, card_region, inspect, probe,
    scaled, stabilize,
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

fn lit(offer: &Offer) -> Vec<usize> {
    offer
        .cards
        .iter()
        .map(|card| {
            let mask = card.mask();
            (0..mask.height())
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
                assert_eq!(panel, Panel::Blocked(Blocked::Incomplete), "{name}");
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
}

#[test]
fn flicker_keeps_the_offer_and_a_reroll_replaces_one_card() {
    let first = offer(mayhem("13-45").1);
    let other = offer(mayhem("silver").1);

    // Every distinct recorded title is far from every other.
    for old in &first.cards {
        for new in &other.cards {
            assert!(old.title_distance(new) > 0.6);
        }
    }
    // The reveal sweep and the settled frame of one offer are the same titles.
    let sweep = offer(mayhem("entrance").1);
    let settled = offer(mayhem("entrance_settled").1);
    let kept = stabilize(Some(&sweep), settled.clone(), &[]);
    assert_eq!(kept.key(), sweep.key(), "flicker must not change the offer");

    // A card still unresolved takes the newer crop but keeps its identity.
    let unresolved = sweep.cards[2].fingerprint();
    let refreshed = stabilize(Some(&sweep), settled.clone(), &[unresolved]);
    assert_eq!(refreshed.key(), sweep.key());
    assert_eq!(refreshed.cards[2].title, settled.cards[2].title);
    assert_eq!(refreshed.cards[0].title, sweep.cards[0].title);

    // Reroll: card 3 shows another title at the same place.
    let mut rerolled = first.clone();
    rerolled.cards[2] = other.cards[2].clone();
    rerolled.cards[2].bounds = first.cards[2].bounds;
    let next = stabilize(Some(&first), rerolled, &[]);
    assert_eq!(next.key().fingerprints[..2], first.key().fingerprints[..2]);
    assert_ne!(next.key().fingerprints[2], first.key().fingerprints[2]);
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
    let (left, top, bottom) = (card.left + 36, card.top + 312, card.top + 364);
    let line_at = |x: i32| {
        let mut image = image.clone();
        paint(&mut image, MAYHEM_ORIGIN, Rect::new(x, top, x + 1, bottom), [255; 3]);
        inspected(&image, QHD, MAYHEM_ORIGIN, MAYHEM)
    };
    assert!(matches!(line_at(left + 11), Panel::Offer(_)), "a hovered card's frame starts there");
    assert_eq!(line_at(left + 12), Panel::Blocked(Blocked::Incomplete));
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
