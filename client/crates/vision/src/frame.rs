//! A grabbed region of the game's client area, addressed in reference coordinates.

use crate::geometry::{Placement, Rect, Size};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    Rgb,
    /// What screen capture returns (alpha ignored).
    Rgba,
}

impl Layout {
    pub const fn bytes_per_pixel(self) -> usize {
        match self {
            Self::Rgb => 3,
            Self::Rgba => 4,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum FrameError {
    #[error("pixel buffer holds {actual} bytes, a {width}x{height} image needs {needed}")]
    ShortBuffer { width: usize, height: usize, needed: usize, actual: usize },
    #[error("a {width}x{height} image does not fit in memory")]
    Overflow { width: usize, height: usize },
}

/// Bytes of a `width` × `height` image with `bpp` bytes per pixel.
pub(crate) fn image_bytes(width: usize, height: usize, bpp: usize) -> Result<usize, FrameError> {
    width.checked_mul(height).and_then(|n| n.checked_mul(bpp)).ok_or(FrameError::Overflow { width, height })
}

/// Borrowed pixels of a client-relative region. `client` is the whole client size (it scales
/// the reference geometry) and `origin` the region's top-left corner inside the client.
#[derive(Debug, Clone, Copy)]
pub struct Frame<'a> {
    data: &'a [u8],
    width: usize,
    height: usize,
    layout: Layout,
    client: Size,
    placement: Placement,
    origin: (i32, i32),
}

/// A rectangle inside the frame's own pixels, guaranteed in bounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Area {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
}

impl Area {
    pub fn count(self) -> usize {
        self.width * self.height
    }
}

impl<'a> Frame<'a> {
    pub fn new(
        data: &'a [u8],
        width: usize,
        height: usize,
        layout: Layout,
        client: Size,
        origin: (i32, i32),
    ) -> Result<Self, FrameError> {
        let needed = image_bytes(width, height, layout.bytes_per_pixel())?;
        if data.len() < needed {
            return Err(FrameError::ShortBuffer { width, height, needed, actual: data.len() });
        }
        Ok(Self { data, width, height, layout, client, placement: Placement::of(client), origin })
    }

    /// Nothing is lit: what a screen grab gives of a game in exclusive full screen.
    pub fn is_black(&self) -> bool {
        self.pixels(Area { x: 0, y: 0, width: self.width, height: self.height }).all(|pixel| brightest(pixel) <= 2)
    }

    pub fn client(&self) -> Size {
        self.client
    }

    /// Where the reference frame lies in the client.
    pub(crate) fn placement(&self) -> Placement {
        self.placement
    }

    pub(crate) fn sample(&self, x: f64, y: f64) -> Option<[u8; 3]> {
        let (x, y) = self.placement.point(x, y);
        let x = x.floor() as i32 - self.origin.0;
        let y = y.floor() as i32 - self.origin.1;
        let (x, y) = (usize::try_from(x).ok()?, usize::try_from(y).ok()?);
        (x < self.width && y < self.height).then(|| self.rgb(x, y))
    }

    /// A reference rectangle in this frame's pixels; `None` when it is not fully inside.
    pub(crate) fn area(&self, reference: Rect) -> Option<Area> {
        let rect = self.placement.rect(reference);
        let (dx, dy) = self.origin;
        self.local(Rect::new(
            rect.left.checked_sub(dx)?,
            rect.top.checked_sub(dy)?,
            rect.right.checked_sub(dx)?,
            rect.bottom.checked_sub(dy)?,
        ))
    }

    /// A rectangle of client pixels in this frame's own; `None` when it is not fully inside.
    pub(crate) fn client_area(&self, rect: Rect) -> Option<Area> {
        self.local(rect.offset(-self.origin.0, -self.origin.1))
    }

    /// The color of a client pixel.
    pub(crate) fn client_rgb(&self, x: i32, y: i32) -> Option<[u8; 3]> {
        let x = usize::try_from(x - self.origin.0).ok()?;
        let y = usize::try_from(y - self.origin.1).ok()?;
        (x < self.width && y < self.height).then(|| self.rgb(x, y))
    }

    fn local(&self, rect: Rect) -> Option<Area> {
        let x = usize::try_from(rect.left).ok()?;
        let y = usize::try_from(rect.top).ok()?;
        let right = usize::try_from(rect.right).ok()?;
        let bottom = usize::try_from(rect.bottom).ok()?;
        (x <= right && y <= bottom && right <= self.width && bottom <= self.height).then(|| Area {
            x,
            y,
            width: right - x,
            height: bottom - y,
        })
    }

    #[inline]
    pub(crate) fn rgb(&self, x: usize, y: usize) -> [u8; 3] {
        let bpp = self.layout.bytes_per_pixel();
        let at = (y * self.width + x) * bpp;
        [self.data[at], self.data[at + 1], self.data[at + 2]]
    }

    /// The pixels of `area`, row by row: one slice per row, so the layout is matched once.
    pub(crate) fn pixels(&self, area: Area) -> impl Iterator<Item = [u8; 3]> + 'a {
        let bpp = self.layout.bytes_per_pixel();
        let (data, stride) = (self.data, self.width * bpp);
        (area.y..area.y + area.height).flat_map(move |y| {
            let start = y * stride + area.x * bpp;
            data[start..start + area.width * bpp].chunks_exact(bpp).map(|p| [p[0], p[1], p[2]])
        })
    }

    pub(crate) fn copy_rgb(&self, area: Area) -> Vec<u8> {
        let mut out = Vec::with_capacity(area.count() * 3);
        out.extend(self.pixels(area).flatten());
        out
    }
}

/// Pillow's integer RGB -> L conversion, so thresholds match `ImageOps.grayscale`.
#[inline]
pub(crate) fn gray([r, g, b]: [u8; 3]) -> u8 {
    let luma = (19595 * u32::from(r) + 38470 * u32::from(g) + 7471 * u32::from(b) + 0x8000) >> 16;
    // The weights sum to 65536, so the luma of 8-bit channels is at most 255.
    u8::try_from(luma).unwrap_or(u8::MAX)
}

#[inline]
pub(crate) fn brightest([r, g, b]: [u8; 3]) -> u8 {
    r.max(g).max(b)
}
