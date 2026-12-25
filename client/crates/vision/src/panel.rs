//! The selection panel detector: the probe of the cards' top band, then the cards.

use crate::{
    card::{Card, FrameColor, Mask, Offer, Title},
    frame::{Area, Frame, brightest, gray},
    geometry::{Profile, Rect, top_strip},
    resample::resize_rgb,
};

/// Why a panel on screen gives no rankable offer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Blocked {
    /// What may be a card, and no title to read (a reveal animation, a window over the panel).
    Incomplete,
    /// An item choice (an event pick) instead of augment cards.
    ItemSelection,
    /// The client size has no measured profile.
    UnsupportedLayout,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Panel {
    None,
    Offer(Offer),
    /// The cards are up and some, or all, are covered or moving (a tooltip, a reroll, the pick).
    Partial(Vec<Option<Card>>),
    Blocked(Blocked),
}

/// Text threshold of the title signature and the OCR input.
pub(crate) const TITLE_TEXT: u8 = 165;

/// A title's rows from the card's top, between the round art (which ends by 63) and the tag
/// pills. One line spans 81 to 87; a long title, or a heading in Arena, puts another above it,
/// from 73.
const TITLE_TOP: i32 = 70;
const TITLE_BOTTOM: i32 = 91;
/// Half of a readable title's crop is darker than this. The reveal's glow, which OCR misreads,
/// lifts it above: over 271 recorded Arena cards, titles read right 99 times in 100 below 61.
const TITLE_BACKGROUND: u8 = 64;
/// The card's frame, the dimmest one under a glow included.
const FRAME_LIGHT: u8 = 90;

/// The share of `reference` whose pixels pass `test`; none of it outside the frame.
fn share(frame: &Frame<'_>, reference: Rect, test: impl Fn([u8; 3]) -> bool) -> f64 {
    let Some(area) = frame.area(reference) else { return 0.0 };
    match area.count() {
        0 => 0.0,
        count => frame.pixels(area).filter(|p| test(*p)).count() as f64 / count as f64,
    }
}

fn bright_border(frame: &Frame<'_>, reference: Rect, threshold: f64) -> bool {
    // `brightest >= threshold` on integers: the threshold is in 0..=255 here.
    let cutoff = threshold.max(0.0).ceil() as u8;
    threshold <= 255.0 && share(frame, reference, |p| brightest(p) >= cutoff) >= 0.30
}

/// Whether enough top strips of one profile are bright, stopping as soon as it is decided.
fn profile_lit(frame: &Frame<'_>, profile: Profile, tolerant: bool) -> bool {
    let needed = if tolerant && profile.len() == 3 { 2 } else { profile.len() };
    let (mut lit, mut left) = (0, profile.len());
    for card in profile {
        left -= 1;
        lit += usize::from(bright_border(frame, top_strip(*card), 135.0));
        if lit >= needed {
            return true;
        }
        if lit + left < needed {
            return false;
        }
    }
    false
}

/// Whether every top strip of some profile is bright. With `tolerant` (only while a panel
/// is already up) two of three suffice, so a tooltip over one card keeps the panel.
pub fn probe(frame: &Frame<'_>, profiles: &[Profile], tolerant: bool) -> bool {
    profiles.iter().any(|profile| !profile.is_empty() && profile_lit(frame, profile, tolerant))
}

/// The median gray of the card's dark interior, or `None` when the interior is not mostly
/// dark (the card is not there, or something bright covers it).
fn card_body_median(frame: &Frame<'_>, reference: Rect) -> Option<f64> {
    let area = frame.area(reference)?;
    let mut histogram = [0usize; 256];
    for pixel in frame.pixels(area) {
        histogram[usize::from(gray(pixel))] += 1;
    }
    let count = area.count();
    let dark: usize = histogram[..125].iter().sum();
    if count == 0 || (dark as f64) < count as f64 * 0.65 {
        return None;
    }
    // numpy's median: the middle value, or the mean of the two middle values.
    let nth = |n: usize| -> f64 {
        let mut seen = 0;
        for (value, hits) in histogram.iter().enumerate() {
            seen += hits;
            if seen > n {
                return value as f64;
            }
        }
        255.0
    };
    Some(if count % 2 == 1 { nth(count / 2) } else { (nth(count / 2 - 1) + nth(count / 2)) / 2.0 })
}

/// An item choice shows square item frames where augment cards show round art.
fn square_item_icon(frame: &Frame<'_>, card: Rect) -> bool {
    let center = (card.left + card.right).div_euclid(2);
    let Some(area) = frame.area(Rect::new(center - 21, card.top + 32, center + 21, card.top + 59)) else {
        return false;
    };
    let crop = frame.copy_rgb(area);
    let small = resize_rgb(&crop, area.width, area.height, 42, 27);
    let column = |x: usize| (0..27).filter(|y| brightest(pixel(&small, 42, x, *y)) >= 168).count();
    (2..7).any(|x| column(x) >= 22) && (35..40).any(|x| column(x) >= 22)
}

fn pixel(rgb: &[u8], width: usize, x: usize, y: usize) -> [u8; 3] {
    let at = (y * width + x) * 3;
    [rgb[at], rgb[at + 1], rgb[at + 2]]
}

/// Whether a title can be trusted: a tooltip hides part of it, a glow washes it out, and a
/// hovered card grows until its bright inner frame enters the crop.
fn title_unobscured(frame: &Frame<'_>, card: Rect, area: Area) -> bool {
    let (width, height) = (area.width, area.height);
    let dark = frame.pixels(area).filter(|p| gray(*p) < TITLE_BACKGROUND).count();
    if dark * 2 <= width * height || !framed(frame, card) {
        return false;
    }
    // Skip 3 reference pixels on each side, where a hovered card's frame starts.
    let margin = (3.0 * f64::from(frame.client().width) / 640.0).round_ties_even() as usize;
    if width <= 2 * margin {
        return false;
    }
    let inner = width - 2 * margin;
    let bright = |x: usize, y: usize| brightest(frame.rgb(area.x + margin + x, area.y + y)) >= 145;
    let full_column = (0..inner).any(|x| (0..height).filter(|y| bright(x, *y)).count() as f64 >= height as f64 * 0.85);
    let full_row = (0..height).any(|y| (0..inner).filter(|x| bright(*x, y)).count() as f64 >= inner as f64 * 0.85);
    !full_column && !full_row
}

/// Whether the card's frame runs down both sides of its title. A tooltip has a dark background
/// and small text, much like a title: what gives it away is the frame it hides.
fn framed(frame: &Frame<'_>, card: Rect) -> bool {
    [(card.left + 1, card.left + 6), (card.right - 6, card.right - 1)].into_iter().all(|(left, right)| {
        frame.area(Rect::new(left, card.top + TITLE_TOP, right, card.top + TITLE_BOTTOM)).is_some_and(|side| {
            let lit = |y: &usize| (0..side.width).any(|x| brightest(frame.rgb(side.x + x, side.y + y)) >= FRAME_LIGHT);
            (0..side.height).filter(lit).count() * 10 >= side.height * 9
        })
    })
}

fn card_present(frame: &Frame<'_>, card: Rect) -> bool {
    let Rect { left, top, right, bottom } = card;
    let Some(body) = card_body_median(frame, Rect::new(left + 12, top + 100, right - 12, bottom - 12)) else {
        return false;
    };
    // Each border strip is compared with the card's own dark interior, so Silver cards (whose
    // metallic side gradient dips to 115-132) pass while dark tooltips over a border do not.
    let border = (body + 60.0).max(90.0);
    [
        Rect::new(left + 15, top + 1, right - 15, top + 6),
        Rect::new(left + 1, top + 20, left + 6, bottom - 20),
        Rect::new(right - 6, top + 20, right - 1, bottom - 20),
        Rect::new(left + 1, top + 74, left + 6, top + 96),
        Rect::new(right - 6, top + 74, right - 1, top + 96),
    ]
    .into_iter()
    .all(|strip| bright_border(frame, strip, border))
}

/// Whether the top of a card shows: its lit edge and sides around a dark corner. A tooltip can
/// hide all three titles at once, and leaves this.
fn card_top(frame: &Frame<'_>, card: Rect) -> bool {
    let Rect { left, top, right, .. } = card;
    let rows = |from: i32, to: i32| Rect::new(from, top + 12, to, top + 24);
    let mostly = |area: Rect, test: fn([u8; 3]) -> bool| share(frame, area, test) >= 0.6;
    mostly(Rect::new(left + 15, top + 1, right - 15, top + 6), |p| brightest(p) >= 135)
        && [rows(left + 1, left + 6), rows(right - 6, right - 1)]
            .into_iter()
            .all(|side| mostly(side, |p| brightest(p) >= 100))
        && [rows(left + 14, left + 30), rows(right - 30, right - 14)]
            .into_iter()
            .all(|corner| mostly(corner, |p| brightest(p) < 80))
}

/// The rarity a card's frame shows, by how much redder than blue its top edge is. Measured on 268
/// recorded cards: +12% of the brightest channel for gold, none for silver, -7% for prismatic,
/// whose shimmer comes close to silver. Between two bands, washed out by a hover's glow or still
/// fading in, it says nothing.
fn frame_color(frame: &Frame<'_>, card: Rect) -> Option<FrameColor> {
    let area = frame.area(top_strip(card))?;
    let lit: Vec<[u8; 3]> = frame.pixels(area).filter(|p| brightest(*p) >= 105).collect();
    if lit.is_empty() {
        return None;
    }
    let brightness = lit.iter().map(|p| usize::from(brightest(*p))).sum::<usize>() / lit.len();
    let warmth = |[r, g, b]: [u8; 3]| (i32::from(r) - i32::from(b)) * 1000 / i32::from(brightest([r, g, b]));
    let mut warmth: Vec<i32> = lit.into_iter().map(warmth).collect();
    let middle = warmth.len() / 2;
    let (_, median, _) = warmth.select_nth_unstable(middle);
    match (*median, brightness) {
        (_, 250..) => None,
        (50.., _) => Some(FrameColor::Gold),
        (-6..=20, _) => Some(FrameColor::Silver),
        (..=-30, 230..) => Some(FrameColor::Prismatic),
        (..=-7 | 21..=49, _) => None,
    }
}

/// Whether the corners of the card's inside are red, as they are when the player gives one up. No other
/// recorded offer has any such pixel there, and a tooltip hides a corner or two.
fn red_corners(frame: &Frame<'_>, card: Rect) -> bool {
    let Rect { left, top, right, bottom } = card;
    let red = |[r, g, b]: [u8; 3]| r > 90 && r / 2 > g.max(b);
    let corners = [(left + 8, top + 10), (right - 22, top + 10), (left + 8, bottom - 24), (right - 22, bottom - 24)];
    corners.into_iter().filter(|(x, y)| share(frame, Rect::new(*x, *y, x + 14, y + 14), red) >= 0.2).count() >= 2
}

fn read_card(frame: &Frame<'_>, card: Rect, arena: bool, leaves: bool) -> Option<Card> {
    let inset = if arena { 10 } else { 9 };
    let rows = (card.top + TITLE_TOP, card.top + TITLE_BOTTOM);
    let area = frame.area(Rect::new(card.left + inset, rows.0, card.right - inset, rows.1))?;
    if !title_unobscured(frame, card, area) {
        return None;
    }
    let mask = Mask::from_fn(area.width, area.height, |x, y| gray(frame.rgb(area.x + x, area.y + y)) >= TITLE_TEXT);
    if mask.is_empty() {
        return None;
    }
    let title = Title::new(area.width, area.height, frame.copy_rgb(area)).ok()?;
    let bounds = crate::geometry::scaled(card, frame.client());
    let reading = Card::new(bounds, title, mask, frame_color(frame, card), leaves);
    if !arena {
        return Some(reading);
    }
    let body = frame.area(Rect::new(card.left + 11, card.top + 96, card.right - 11, card.bottom - 12))?;
    let description = Title::new(body.width, body.height, frame.copy_rgb(body)).ok()?;
    Some(reading.with_description(description))
}

/// Inspects the card area. Profiles are tried in order: the first complete one wins, else the
/// one with the most readable cards.
pub fn inspect(frame: &Frame<'_>, profiles: &[Profile]) -> Panel {
    if !frame.client().is_supported() || profiles.iter().all(|p| p.is_empty()) {
        return Panel::Blocked(Blocked::UnsupportedLayout);
    }
    // The readable cards, then the ones in sight.
    let mut most = (0, 0);
    let mut partial = Vec::new();
    for profile in profiles.iter().filter(|p| !p.is_empty()) {
        let present: Vec<bool> = profile.iter().map(|card| card_present(frame, *card)).collect();
        // Two square icons make an item choice: the resize behind each one is skipped after that.
        let arena = *profile == crate::ARENA_THREE;
        let item_selection = !arena
            && profile
                .iter()
                .zip(&present)
                .filter(|(card, visible)| **visible && square_item_icon(frame, **card))
                .take(2)
                .count()
                == 2;
        if item_selection {
            return Panel::Blocked(Blocked::ItemSelection);
        }
        let leaves = arena && profile.iter().any(|card| red_corners(frame, *card));
        let cards: Vec<Option<Card>> = profile
            .iter()
            .zip(&present)
            .map(|(card, visible)| if *visible { read_card(frame, *card, arena, leaves) } else { None })
            .collect();
        let readable = cards.iter().flatten().count();
        if readable == cards.len() {
            return Panel::Offer(Offer { cards: cards.into_iter().flatten().collect() });
        }
        let in_sight =
            profile.iter().zip(&present).filter(|(card, visible)| **visible || card_top(frame, **card)).count();
        if (readable, in_sight) > most {
            most = (readable, in_sight);
            partial = cards;
        }
    }
    match most {
        (0, 0) => Panel::None,
        // One dark shape in the scenery can look like a card: it holds an offer only for a while.
        (0, 1) => Panel::Blocked(Blocked::Incomplete),
        _ => Panel::Partial(partial),
    }
}
