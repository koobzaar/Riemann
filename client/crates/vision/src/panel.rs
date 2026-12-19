//! The selection panel detector: the probe of the cards' top band, then the cards.

use crate::{
    card::{Card, Details, FrameColor, Mask, Offer, Title},
    frame::{Area, Frame, brightest, gray},
    geometry::{Profile, Rect, top_strip},
    resample::resize_rgb,
};

/// Why a panel on screen gives no rankable offer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Blocked {
    /// Some cards are visible but not all, or a title is covered (tooltip, reveal animation).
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
    /// Arena: some cards were read, the others are covered or moving (hovered, rerolled, picked).
    Partial(Vec<Option<Card>>),
    Blocked(Blocked),
}

/// Text threshold of the title signature and the OCR input.
pub(crate) const TITLE_TEXT: u8 = 165;

fn bright_border(frame: &Frame<'_>, reference: Rect, threshold: f64) -> bool {
    let Some(area) = frame.area(reference) else { return false };
    let count = area.count();
    if count == 0 || threshold > 255.0 {
        return false;
    }
    // `brightest >= threshold` on integers: the threshold is in 0..=255 here.
    let cutoff = threshold.max(0.0).ceil() as u8;
    let bright = frame.pixels(area).filter(|p| brightest(*p) >= cutoff).count();
    bright as f64 / count as f64 >= 0.30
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

/// A hovered card grows and its bright inner frame enters the title crop; a tooltip makes
/// the crop bright. Either way the title cannot be trusted.
fn title_unobscured(frame: &Frame<'_>, area: Area) -> bool {
    let (width, height) = (area.width, area.height);
    let dark = frame.pixels(area).filter(|p| gray(*p) < 135).count();
    if (dark as f64) < (width * height) as f64 * 0.45 {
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

fn frame_color(frame: &Frame<'_>, card: Rect) -> Option<FrameColor> {
    let area = frame.area(top_strip(card))?;
    let mut gold = 0;
    let mut violet = 0;
    let mut silver = 0;
    for [r, g, b] in frame.pixels(area) {
        if r > 135 && g > 80 && r.saturating_sub(b) > 45 {
            gold += 1;
        } else if b > 170 && r > 140 && b.saturating_sub(g) >= 10 {
            violet += 1;
        } else if g > 105 && r.abs_diff(b) < 25 {
            silver += 1;
        }
    }
    if gold * 4 > area.count() {
        Some(FrameColor::Gold)
    } else if violet * 8 > area.count() {
        Some(FrameColor::Prismatic)
    } else if silver * 3 > area.count() {
        Some(FrameColor::Silver)
    } else {
        None
    }
}

fn read_card(frame: &Frame<'_>, card: Rect, details: bool) -> Option<Card> {
    let inset = if details { 10 } else { 9 };
    let area = frame.area(Rect::new(card.left + inset, card.top + 78, card.right - inset, card.top + 91))?;
    if !title_unobscured(frame, area) {
        return None;
    }
    let mask = Mask::from_fn(area.width, area.height, |x, y| gray(frame.rgb(area.x + x, area.y + y)) >= TITLE_TEXT);
    if mask.is_empty() {
        return None;
    }
    let title = Title::new(area.width, area.height, frame.copy_rgb(area)).ok()?;
    let reading = Card::new(crate::geometry::scaled(card, frame.client()), title, mask);
    if !details {
        return Some(reading);
    }
    let body = frame.area(Rect::new(card.left + 11, card.top + 96, card.right - 11, card.bottom - 12))?;
    let numbers = Mask::from_fn(body.width, body.height, |x, y| gray(frame.rgb(body.x + x, body.y + y)) >= TITLE_TEXT);
    let description = Title::new(body.width, body.height, frame.copy_rgb(body)).ok()?;
    Some(reading.with_details(Details { description, color: frame_color(frame, card) }, numbers))
}

/// Inspects the card area. Profiles are tried in order; the first complete one wins.
pub fn inspect(frame: &Frame<'_>, profiles: &[Profile]) -> Panel {
    if !frame.client().is_supported() || profiles.iter().all(|p| p.is_empty()) {
        return Panel::Blocked(Blocked::UnsupportedLayout);
    }
    let mut incomplete = false;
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
        if arena {
            let cards: Vec<Option<Card>> = profile
                .iter()
                .zip(&present)
                .map(|(card, visible)| if *visible { read_card(frame, *card, true) } else { None })
                .collect();
            if cards.iter().all(Option::is_some) {
                return Panel::Offer(Offer { cards: cards.into_iter().flatten().collect() });
            }
            if cards.iter().any(Option::is_some) {
                return Panel::Partial(cards);
            }
            incomplete |= present.iter().any(|p| *p);
            continue;
        }
        if !present.iter().all(|p| *p) {
            incomplete |= present.iter().any(|p| *p);
            continue;
        }
        let Some(cards) = profile.iter().map(|card| read_card(frame, *card, false)).collect::<Option<Vec<_>>>() else {
            return Panel::Blocked(Blocked::Incomplete);
        };
        return Panel::Offer(Offer { cards });
    }
    if incomplete { Panel::Blocked(Blocked::Incomplete) } else { Panel::None }
}
