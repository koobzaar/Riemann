//! Offered cards, their title signatures, and how an offer stays the same offer.

use std::{
    hash::{DefaultHasher, Hash, Hasher},
    sync::Arc,
};

use crate::{
    frame::{FrameError, image_bytes},
    geometry::Rect,
};

/// Share of differing title pixels (over their union) below which two crops are the same
/// title. Distinct titles in the recorded Mayhem frames differ by at least 0.70; glow and
/// animation flicker on one title stays far below this.
pub const SAME_TITLE_DISTANCE: f64 = 0.25;

/// The same for Arena's cards, whose glow is stronger: the recorded titles stay within 0.41 of
/// themselves from 75% to 130% of their brightness, and two distinct ones differ by 0.84.
const SAME_ARENA_TITLE_DISTANCE: f64 = 0.5;

/// Share of differing pixels in one glyph-sized patch from which the text may have changed.
/// A glow spreads its few pixels over every glyph; another digit changes most of one patch.
const CHANGED_PATCH_DISTANCE: f64 = 0.30;

/// A card title crop, packed RGB.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Title {
    width: usize,
    height: usize,
    rgb: Vec<u8>,
}

impl Title {
    pub fn new(width: usize, height: usize, rgb: Vec<u8>) -> Result<Self, FrameError> {
        let needed = image_bytes(width, height, 3)?;
        if rgb.len() != needed {
            return Err(FrameError::ShortBuffer { width, height, needed, actual: rgb.len() });
        }
        Ok(Self { width, height, rgb })
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn rgb(&self) -> &[u8] {
        &self.rgb
    }
}

/// The bright title text (gray ≥ 165), one bit per pixel.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Mask {
    width: usize,
    height: usize,
    bits: Vec<u64>,
}

impl Mask {
    pub(crate) fn from_fn(width: usize, height: usize, lit: impl Fn(usize, usize) -> bool) -> Self {
        let mut bits = vec![0u64; (width * height).div_ceil(64)];
        for y in 0..height {
            for x in 0..width {
                if lit(x, y) {
                    let index = y * width + x;
                    bits[index / 64] |= 1 << (index % 64);
                }
            }
        }
        Self { width, height, bits }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    /// Whether `(x, y)` is lit; false outside the mask.
    pub fn get(&self, x: usize, y: usize) -> bool {
        if x >= self.width || y >= self.height {
            return false;
        }
        let index = y * self.width + x;
        self.bits[index / 64] >> (index % 64) & 1 == 1
    }

    pub fn is_empty(&self) -> bool {
        self.bits.iter().all(|word| *word == 0)
    }

    fn fingerprint(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        self.hash(&mut hasher);
        hasher.finish()
    }

    /// 0.0 for identical masks, 1.0 for disjoint or differently shaped ones.
    pub fn distance(&self, other: &Self) -> f64 {
        if (self.width, self.height) != (other.width, other.height) {
            return 1.0;
        }
        let (mut union, mut differ) = (0u32, 0u32);
        for (a, b) in self.bits.iter().zip(&other.bits) {
            union += (a | b).count_ones();
            differ += (a ^ b).count_ones();
        }
        if union == 0 { 0.0 } else { f64::from(differ) / f64::from(union) }
    }

    /// Whether some `side`-pixel patch of text differs, as a digit that changed does.
    fn patch_changed(&self, other: &Self, side: usize) -> bool {
        if (self.width, self.height) != (other.width, other.height) {
            return true;
        }
        let side = side.max(1);
        let enough = (side * side / 10).max(4);
        (0..self.height).step_by(side).any(|top| {
            (0..self.width).step_by(side).any(|left| {
                let (mut union, mut differ) = (0usize, 0usize);
                for y in top..(top + side).min(self.height) {
                    for x in left..(left + side).min(self.width) {
                        let (a, b) = (self.get(x, y), other.get(x, y));
                        union += usize::from(a || b);
                        differ += usize::from(a != b);
                    }
                }
                union >= enough && differ as f64 >= union as f64 * CHANGED_PATCH_DISTANCE
            })
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FrameColor {
    Silver,
    Gold,
    Prismatic,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Details {
    pub description: Title,
    pub color: Option<FrameColor>,
}

#[derive(Debug, Clone)]
pub struct Card {
    /// Client pixels.
    pub bounds: Rect,
    pub title: Arc<Title>,
    pub details: Option<Arc<Details>>,
    mask: Arc<Mask>,
    /// The bright text of the description.
    numbers: Option<Arc<Mask>>,
    fingerprint: u64,
}

impl Card {
    pub fn new(bounds: Rect, title: Title, mask: Mask) -> Self {
        let fingerprint = mask.fingerprint();
        Self { bounds, title: Arc::new(title), mask: Arc::new(mask), numbers: None, fingerprint, details: None }
    }

    pub(crate) fn with_details(mut self, details: Details, numbers: Mask) -> Self {
        // A rerolled shard may keep its title while its percentage changes.
        let mut hasher = DefaultHasher::new();
        (self.fingerprint, details.color, &numbers).hash(&mut hasher);
        self.fingerprint = hasher.finish();
        self.details = Some(Arc::new(details));
        self.numbers = Some(Arc::new(numbers));
        self
    }

    pub fn mask(&self) -> &Mask {
        &self.mask
    }

    /// Identity of the title text, stable across frames of the same card.
    pub fn fingerprint(&self) -> u64 {
        self.fingerprint
    }

    pub fn title_distance(&self, other: &Self) -> f64 {
        if self.fingerprint == other.fingerprint {
            0.0
        } else if self.details.is_some() != other.details.is_some() {
            1.0
        } else {
            self.mask.distance(&other.mask)
        }
    }

    fn same_title(&self, other: &Self) -> bool {
        let limit = if self.details.is_some() { SAME_ARENA_TITLE_DISTANCE } else { SAME_TITLE_DISTANCE };
        self.title_distance(other) < limit
    }

    /// Whether a card with the same title may say something else: another number or rarity.
    fn text_changed(&self, other: &Self) -> bool {
        let (Some(a), Some(b)) = (&self.numbers, &other.numbers) else { return false };
        let side = self.title.height() / 3;
        let color = |card: &Self| card.details.as_ref().and_then(|d| d.color);
        matches!((color(self), color(other)), (Some(x), Some(y)) if x != y)
            || self.mask.patch_changed(&other.mask, side)
            || a.patch_changed(b, side)
    }
}

impl PartialEq for Card {
    fn eq(&self, other: &Self) -> bool {
        self.bounds == other.bounds && self.fingerprint == other.fingerprint && self.title == other.title
    }
}

impl Eq for Card {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    pub cards: Vec<Card>,
}

/// What makes two offers the same: every card's title identity, in order.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct OfferKey {
    pub fingerprints: Vec<u64>,
}

impl Offer {
    pub fn key(&self) -> OfferKey {
        OfferKey { fingerprints: self.cards.iter().map(|c| c.fingerprint()).collect() }
    }
}

/// Keeps each previous card whose title only flickered (glow, animation), so the offer key,
/// the ranking and the badges hold until a real change. A kept card listed in `refresh` (its
/// title did not resolve) keeps its identity but takes the new crop: the first crop of an
/// offer can catch the reveal's light sweep, and reading only that image would leave the card
/// without a badge until the offer closes. So does an Arena card whose numbers may have changed
/// under the same title: its new `details` tell the engine to read it again.
pub fn stabilize(previous: Option<&Offer>, offer: Offer, refresh: &[u64]) -> Offer {
    let Some(previous) = previous else { return offer };
    if previous.cards.len() != offer.cards.len() {
        return offer;
    }
    let cards = previous
        .cards
        .iter()
        .zip(offer.cards)
        .map(|(old, new)| {
            if old.bounds != new.bounds || !old.same_title(&new) {
                new
            } else if refresh.contains(&old.fingerprint) || old.text_changed(&new) {
                Card { title: new.title, details: new.details, mask: new.mask, numbers: new.numbers, ..old.clone() }
            } else {
                old.clone()
            }
        })
        .collect();
    Offer { cards }
}
