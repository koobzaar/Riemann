//! Card geometry. Profiles are measured in a 640 × 360 reference frame
//! (`crates/testdata/recorded/geometry.md`) and scaled to the client size.

/// A half-open rectangle `[left, right) × [top, bottom)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Rect {
    pub const fn new(left: i32, top: i32, right: i32, bottom: i32) -> Self {
        Self { left, top, right, bottom }
    }

    pub const fn width(self) -> i32 {
        self.right - self.left
    }

    pub const fn height(self) -> i32 {
        self.bottom - self.top
    }

    pub fn union(self, other: Self) -> Self {
        Self::new(
            self.left.min(other.left),
            self.top.min(other.top),
            self.right.max(other.right),
            self.bottom.max(other.bottom),
        )
    }

    pub const fn offset(self, dx: i32, dy: i32) -> Self {
        Self::new(self.left + dx, self.top + dy, self.right + dx, self.bottom + dy)
    }

    pub const fn contains(self, inner: Self) -> bool {
        inner.left >= self.left && inner.top >= self.top && inner.right <= self.right && inner.bottom <= self.bottom
    }
}

/// A client area size in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

impl Size {
    pub const fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    /// The layouts the profiles were measured on (16:9 at 1080p and 1440p).
    pub fn is_supported(self) -> bool {
        matches!((self.width, self.height), (1920, 1080) | (2560, 1440))
    }
}

pub const REFERENCE: Size = Size::new(640, 360);

/// One card layout: the card rectangles left to right, in reference pixels.
pub type Profile = &'static [Rect];

const fn r(left: i32, top: i32, right: i32, bottom: i32) -> Rect {
    Rect::new(left, top, right, bottom)
}

pub const MAYHEM_FOUR: Profile =
    &[r(82, 64, 190, 241), r(205, 64, 313, 241), r(328, 64, 436, 241), r(451, 64, 559, 241)];
pub const MAYHEM_THREE: Profile = &[r(143, 64, 251, 241), r(266, 64, 374, 241), r(389, 64, 497, 241)];

/// The layouts each mode can show, tried in order.
pub const MAYHEM: &[Profile] = &[MAYHEM_FOUR, MAYHEM_THREE];

/// Arena's three cards at 1080p start at (444,180), (798,180) and (1152,180).
pub const ARENA_THREE: Profile = &[r(148, 60, 255, 236), r(266, 60, 374, 236), r(384, 60, 492, 236)];
pub const ARENA: &[Profile] = &[ARENA_THREE];

/// Reference pixels to client pixels, rounding half to even as Python's `round`.
pub fn scaled(rect: Rect, size: Size) -> Rect {
    let x = |v: i32| scale(v, size.width, REFERENCE.width);
    let y = |v: i32| scale(v, size.height, REFERENCE.height);
    Rect::new(x(rect.left), y(rect.top), x(rect.right), y(rect.bottom))
}

fn scale(value: i32, size: u32, reference: u32) -> i32 {
    let exact = f64::from(value) * f64::from(size) / f64::from(reference);
    // Profiles are a few hundred reference pixels and sizes a few thousand: the result is far
    // inside i32, so the saturating float-to-int conversion never saturates.
    exact.round_ties_even() as i32
}

/// The strip under a card's top border that the probe samples.
pub(crate) const fn top_strip(card: Rect) -> Rect {
    r(card.left + 15, card.top + 1, card.right - 15, card.top + 6)
}

fn union_scaled(rects: impl Iterator<Item = Rect>, size: Size) -> Option<Rect> {
    rects.map(|rect| scaled(rect, size)).reduce(Rect::union)
}

/// Client-relative band holding every card's top strip: what the probe grabs.
pub fn band_region(profiles: &[Profile], size: Size) -> Option<Rect> {
    union_scaled(profiles.iter().flat_map(|p| p.iter().copied().map(top_strip)), size)
}

/// Client-relative box of every card: what inspection grabs.
pub fn card_region(profiles: &[Profile], size: Size) -> Option<Rect> {
    union_scaled(profiles.iter().flat_map(|p| p.iter().copied()), size)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regions_follow_reference_geometry() {
        // Hand values from crates/testdata/recorded/geometry.md: Mayhem top strips x 97-544, y 65-70; cards x 82-559,
        // y 64-241.
        let hd = Size::new(1920, 1080);
        let qhd = Size::new(2560, 1440);
        assert_eq!(band_region(MAYHEM, hd), Some(Rect::new(291, 195, 1632, 210)));
        assert_eq!(band_region(MAYHEM, qhd), Some(Rect::new(388, 260, 2176, 280)));
        assert_eq!(card_region(MAYHEM, hd), Some(Rect::new(246, 192, 1677, 723)));
        assert_eq!(card_region(MAYHEM, qhd), Some(Rect::new(328, 256, 2236, 964)));
        assert_eq!(band_region(&[], hd), None);
    }
}
