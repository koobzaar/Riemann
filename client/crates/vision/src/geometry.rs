//! Card geometry. Profiles are measured in a 640 × 360 reference frame
//! (`crates/testdata/recorded/geometry.md`) and placed in the client as the game places its
//! selection panel (`Placement`).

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

    /// Whether a selection panel in a client this large can be read: League's own smallest
    /// window, 1024 × 768, still gives a title two client pixels to the reference one.
    pub fn is_supported(self) -> bool {
        Placement::of(self).scale >= LEAST_SCALE
    }

    /// The sizes the HUD and the scoreboard of Arena were measured at. Their small numbers do not
    /// survive a resizing as a title does, and where the game puts them in a client of another
    /// shape is not known.
    pub fn has_measured_hud(self) -> bool {
        matches!((self.width, self.height), (1920, 1080) | (2560, 1440))
    }
}

pub const REFERENCE: Size = Size::new(640, 360);

/// The panel's canvas is 4:3: this wide, in the middle of the reference frame.
const CANVAS_WIDTH: f64 = 480.0;
const LEAST_SCALE: f64 = 2.0;

/// Where the reference frame lies in a client. The game lays its selection panel out on a canvas
/// of 1600 × 1200 that is as tall as the client, hangs from the middle of its bottom edge and
/// ignores the HUD scale of the options (`uibase` of the augment selection, in the game files).
/// So a client of another shape moves the cards and never stretches them, and one of another size
/// scales them by its height alone. The reference frame is that canvas at 0.3, with 80 more on
/// each side: in 16:9 it is the whole client, as measured at 1080p and at 1440p.
///
/// A client narrower than the canvas (5:4) is taken to shrink it to its width. None was measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
    /// Client pixels in a reference pixel.
    scale: f64,
    left: f64,
    top: f64,
}

impl Placement {
    pub fn of(client: Size) -> Self {
        let (width, height) = (f64::from(client.width), f64::from(client.height));
        let scale = (width / CANVAS_WIDTH).min(height / f64::from(REFERENCE.height));
        Self {
            scale,
            left: width / 2.0 - f64::from(REFERENCE.width) / 2.0 * scale,
            top: height - f64::from(REFERENCE.height) * scale,
        }
    }

    pub fn scale(self) -> f64 {
        self.scale
    }

    /// The client pixel of a reference point.
    pub fn point(self, x: f64, y: f64) -> (f64, f64) {
        (self.left + x * self.scale, self.top + y * self.scale)
    }

    /// Reference pixels to client pixels, rounding half to even as Python's `round`.
    pub fn rect(self, rect: Rect) -> Rect {
        // Profiles are a few hundred reference pixels and sizes a few thousand: the result is far
        // inside i32, so the saturating float-to-int conversion never saturates.
        let round = |value: f64| value.round_ties_even() as i32;
        let (left, top) = self.point(f64::from(rect.left), f64::from(rect.top));
        let (right, bottom) = self.point(f64::from(rect.right), f64::from(rect.bottom));
        Rect::new(round(left), round(top), round(right), round(bottom))
    }
}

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

/// A reference rectangle in the pixels of a client of `size`.
pub fn scaled(rect: Rect, size: Size) -> Rect {
    Placement::of(size).rect(rect)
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

    /// The cards keep their size and stay in the middle: what the client has beside 16:9 is
    /// scenery. In 4:3 the four cards of Mayhem reach from one side to the other.
    #[test]
    fn a_client_of_another_shape_moves_the_cards_and_never_stretches_them() {
        let hd = card_region(MAYHEM, Size::new(1920, 1080)).expect("cards");
        for (width, shift) in [(2560, 320), (3440, 760), (5120, 1600), (1728, -96), (1440, -240)] {
            let size = Size::new(width, 1080);
            assert_eq!(card_region(MAYHEM, size), Some(hd.offset(shift, 0)), "{width} wide");
            assert!(size.is_supported() && !size.has_measured_hud(), "{width} wide");
        }
        assert_eq!(card_region(MAYHEM, Size::new(1440, 1080)).map(|cards| (cards.left, cards.right)), Some((6, 1437)));
        // Twice as large, as the 4:3 canvas at 0.3: 1024 x 768 is 0.64 of it.
        let least = card_region(MAYHEM, Size::new(1024, 768)).expect("cards");
        assert_eq!(least, Rect::new(4, 137, 1022, 514));
        // Narrower than the canvas, the cards stand on the bottom edge.
        let tall = Size::new(1280, 1024);
        assert_eq!(scaled(Rect::new(80, 0, 560, 360), tall), Rect::new(0, 64, 1280, 1024));
    }

    #[test]
    fn a_client_is_read_from_the_smallest_window_of_the_game_up() {
        for (width, height) in [(1024, 768), (1280, 720), (1366, 768), (1600, 900), (3840, 2160), (3440, 1440)] {
            assert!(Size::new(width, height).is_supported(), "{width} x {height}");
        }
        for (width, height) in [(800, 600), (1279, 719), (300, 200), (0, 0), (4000, 700)] {
            assert!(!Size::new(width, height).is_supported(), "{width} x {height}");
        }
        // The rest of the HUD of Arena is read only where it was measured.
        let measured = [(1920, 1080), (2560, 1440)];
        assert!(measured.into_iter().all(|(width, height)| Size::new(width, height).has_measured_hud()));
        let other = [(1600, 900), (3840, 2160), (1920, 1200), (3440, 1440), (1024, 768)];
        assert!(!other.into_iter().any(|(width, height)| Size::new(width, height).has_measured_hud()));
    }
}
