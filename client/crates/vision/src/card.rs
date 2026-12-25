//! Offered cards, their title signatures, and how an offer stays the same offer.

use std::{
    hash::{DefaultHasher, Hash, Hasher},
    sync::Arc,
};

use crate::{
    frame::{FrameError, image_bytes},
    geometry::Rect,
};

/// Two crops are the same title when the fainter one's lit pixels are nearly all lit in the other.
/// A glow, a hover or a fade adds or drops pixels around every letter, which leaves this share
/// low; another title puts its letters elsewhere. Over 107 recorded offers a title stays within
/// 0.22 of itself and two titles differ by at least 0.26.
pub const SAME_TITLE_DISTANCE: f64 = 0.25;

/// The same share within one glyph-sized patch, from which a title that stayed the same may
/// still read as another. Any two titles of those offers differ this much in some patch.
const CHANGED_PATCH_DISTANCE: f64 = 0.35;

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

    /// The share of the fainter mask that the other lacks: 0.0 when one holds the other, 1.0 for
    /// disjoint or differently shaped ones.
    pub fn distance(&self, other: &Self) -> f64 {
        if (self.width, self.height) != (other.width, other.height) {
            return 1.0;
        }
        let mut lit = Lit::default();
        for (a, b) in self.bits.iter().zip(&other.bits) {
            lit.first += a.count_ones();
            lit.second += b.count_ones();
            lit.both += (a & b).count_ones();
        }
        lit.missing()
    }

    /// Whether some `side`-pixel patch with text in both masks differs, as another letter does.
    fn patch_changed(&self, other: &Self, side: usize) -> bool {
        let side = side.max(1);
        let enough = u32::try_from(side * side / 10).unwrap_or(u32::MAX).max(4);
        (0..self.height).step_by(side).any(|top| {
            (0..self.width).step_by(side).any(|left| {
                let mut lit = Lit::default();
                for y in top..(top + side).min(self.height) {
                    for x in left..(left + side).min(self.width) {
                        let (a, b) = (self.get(x, y), other.get(x, y));
                        lit.first += u32::from(a);
                        lit.second += u32::from(b);
                        lit.both += u32::from(a && b);
                    }
                }
                lit.first.min(lit.second) >= enough && lit.missing() >= CHANGED_PATCH_DISTANCE
            })
        })
    }
}

/// Lit pixels of two masks, and those lit in both.
#[derive(Default)]
struct Lit {
    first: u32,
    second: u32,
    both: u32,
}

impl Lit {
    fn missing(&self) -> f64 {
        let fainter = self.first.min(self.second);
        if fainter == 0 { 1.0 } else { 1.0 - f64::from(self.both) / f64::from(fainter) }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FrameColor {
    Silver,
    Gold,
    Prismatic,
}

#[derive(Debug, Clone)]
pub struct Card {
    /// Client pixels.
    pub bounds: Rect,
    pub title: Arc<Title>,
    /// The rarity its frame shows, when it can be told.
    pub color: Option<FrameColor>,
    /// The text under the title (Arena).
    pub description: Option<Arc<Title>>,
    /// An augment of the player to give up, and not one to take (Arena).
    pub leaves: bool,
    mask: Arc<Mask>,
    fingerprint: u64,
    /// The last frame hid it, so what it says may have changed since it was read.
    covered: bool,
}

impl Card {
    pub(crate) fn new(bounds: Rect, title: Title, mask: Mask, color: Option<FrameColor>, leaves: bool) -> Self {
        // Two shards of one offer may share a title: their place tells them apart.
        let mut hasher = DefaultHasher::new();
        (bounds, &mask, leaves).hash(&mut hasher);
        let fingerprint = hasher.finish();
        Self {
            bounds,
            title: Arc::new(title),
            color,
            description: None,
            leaves,
            mask: Arc::new(mask),
            fingerprint,
            covered: false,
        }
    }

    pub(crate) fn with_description(self, description: Title) -> Self {
        Self { description: Some(Arc::new(description)), ..self }
    }

    pub fn mask(&self) -> &Mask {
        &self.mask
    }

    /// Identity of the card on screen, stable across frames.
    pub fn fingerprint(&self) -> u64 {
        self.fingerprint
    }

    pub fn title_distance(&self, other: &Self) -> f64 {
        self.mask.distance(&other.mask)
    }

    /// Whether a card with the same title may say something else: a close title, another rarity
    /// or, on an Arena card, other numbers. A reroll hides the card for a moment; comparing the
    /// description instead would trip on the mouse pointer resting over it.
    fn text_changed(&self, new: &Self) -> bool {
        self.covered && self.description.is_some()
            || matches!((self.color, new.color), (Some(old), Some(new)) if old != new)
            || self.mask.patch_changed(&new.mask, self.title.height() / 5)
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

    /// Whether the player gives up the card picked.
    pub fn removal(&self) -> bool {
        self.cards.iter().any(|card| card.leaves)
    }

    /// The offer once it is out of sight: what its cards say may have changed when they are back.
    pub fn hidden(mut self) -> Self {
        self.cards.iter_mut().for_each(|card| card.covered = true);
        self
    }
}

/// An offer carried over to the next frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Followed {
    pub offer: Offer,
    /// Cards still themselves that may say something else, to be read again.
    pub changed: Vec<u64>,
}

/// Follows an offer into the next frame, so its ranking and badges hold until a real change:
/// a card stays itself while its title only flickers, and while the frame does not show it
/// (`None`: a tooltip, a reroll on its way). Without an offer to follow, every card must show.
///
/// A card kept also keeps the image it was read from, unless `refresh` asks for the newest one
/// (it did not resolve: the first image of an offer can catch the reveal) or its text may have
/// changed.
pub fn stabilize(previous: Option<&Offer>, seen: Vec<Option<Card>>, refresh: impl Fn(u64) -> bool) -> Option<Followed> {
    let same_place = |old: &Card, new: &Option<Card>| new.as_ref().is_none_or(|new| new.bounds == old.bounds);
    let previous = previous.filter(|offer| {
        offer.cards.len() == seen.len() && offer.cards.iter().zip(&seen).all(|(old, new)| same_place(old, new))
    });
    let Some(previous) = previous else {
        let cards = seen.into_iter().collect::<Option<Vec<_>>>()?;
        return Some(Followed { offer: Offer { cards }, changed: Vec::new() });
    };
    let mut changed = Vec::new();
    let follow = |(old, new): (&Card, Option<Card>)| {
        let Some(new) = new else { return Card { covered: true, ..old.clone() } };
        if old.leaves != new.leaves || old.title_distance(&new) >= SAME_TITLE_DISTANCE {
            return new;
        }
        let text_changed = old.text_changed(&new);
        if text_changed {
            changed.push(old.fingerprint);
        }
        if text_changed || refresh(old.fingerprint) {
            Card { fingerprint: old.fingerprint, ..new }
        } else {
            Card { covered: false, ..old.clone() }
        }
    };
    let cards = previous.cards.iter().zip(seen).map(follow).collect();
    Some(Followed { offer: Offer { cards }, changed })
}
