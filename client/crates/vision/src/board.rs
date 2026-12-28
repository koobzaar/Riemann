//! The Arena scoreboard (Tab): the augments of the player's team and of the opponents beside it.
//! Measured on 2560 × 1440 captures; `crates/testdata/recorded/geometry.md` has the numbers.

use crate::{
    Frame, FrameColor, Rect, Size, Title,
    frame::{Area, brightest},
};

/// The flat strip between the first player's two rows of augments, with the second row, in reference pixels.
pub const PROBE: Rect = Rect::new(225, 145, 263, 158);
const STRIP: Rect = Rect::new(225, 145, 263, 146);
/// Both columns of augments, with the champion names and the tooltip over them.
pub const REGION: Rect = Rect::new(200, 103, 440, 316);

/// Measures below are in 1440p pixels.
const MEASURED_HEIGHT: f64 = 1440.0;
const COLUMNS: [(f64, f64); 2] = [(923.2, 556.0), (1454.2, 555.0)];
const PLAYERS: usize = 3;
const PLAYER_PITCH: f64 = 245.0;
const SLOT_PITCH: (f64, f64) = (51.6, 52.6);
pub const SLOTS: usize = 6;
const CELL: [u8; 3] = [12, 28, 35];
/// A slot with nothing in it is a hole in the panel. Other windows of the game, such as the shop, are as flat as the panel.
const HOLE: [u8; 3] = [5, 12, 11];
const TOOLTIP_EDGE: [u8; 3] = [165, 138, 82];
const TOOLTIP_BODY: [u8; 3] = [8, 12, 16];

/// The icon is compared on this grid, cut above the stars.
const GRID: usize = 16;
const ROWS: std::ops::Range<usize> = 2..12;
const COLS: std::ops::Range<usize> = 1..15;
const CELLS: usize = 140;
/// The part of the icon file that the tile shows.
const ICON_SCALE: f64 = 0.93;
const NORM: f32 = 320.0;
const SAME: f32 = 0.88;
/// Icons this close to the best cannot be told apart.
const TIE: f32 = 0.010;

fn near(a: [u8; 3], b: [u8; 3], tolerance: u8) -> bool {
    a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= tolerance)
}

/// Whether nearly all of an area has one color.
fn plain(frame: &Frame<'_>, area: Area, color: [u8; 3]) -> bool {
    area.count() > 0 && frame.pixels(area).filter(|p| near(*p, color, 8)).count() * 20 >= area.count() * 19
}

/// Whether the scoreboard is open. Cheap: a few thousand pixels.
pub fn probe(frame: &Frame<'_>) -> bool {
    let first = Place { scale: f64::from(frame.client().height) / MEASURED_HEIGHT, side: 0, player: 0 };
    frame.area(STRIP).is_some_and(|strip| plain(frame, strip, CELL))
        // Nobody holds six augments: the second row always has a hole.
        && (SLOTS / 2..SLOTS).any(|slot| first.inside(frame, slot).is_some_and(|area| plain(frame, area, HOLE)))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Slot {
    Empty,
    /// Something is there that no reference matches.
    Unread,
    /// The references drawn like it, and its stars (`None` when it has none).
    Seen {
        icons: Vec<usize>,
        stars: Option<u8>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// The champion's name as drawn. The player's name above it is never kept.
    pub champion: Title,
    /// The game writes the local player's name in gold.
    pub own: bool,
    pub slots: Vec<Slot>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    /// Rows with nothing over their augments.
    pub rows: Vec<Row>,
    /// The row and slot under the cursor, and the name its tooltip gives.
    pub hovered: Option<(usize, usize, Title)>,
}

/// An augment icon as the scoreboard draws it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Icon {
    pub color: FrameColor,
    pub cells: Vec<i8>,
}

impl Icon {
    /// From the game's own icon file over black.
    pub fn of_file(frame: &Frame<'_>) -> Option<Self> {
        let Size { width, height } = frame.client();
        let (x, y) = (f64::from(width) / 2.0, f64::from(height) / 2.0);
        let whole = Rect::new(0, 0, i32::try_from(width).ok()?, i32::try_from(height).ok()?);
        let cells = cells(&Light::of(frame, whole)?, x, y, x.min(y) * ICON_SCALE, 6)?;
        Some(Self {
            color: color(frame, frame.client_area(whole)?)?,
            cells: cells.iter().map(|v| (v * NORM).round() as i8).collect(),
        })
    }
}

/// Brightness of a rectangle of the client, sampled between pixels.
struct Light {
    values: Vec<f32>,
    area: Area,
    /// The area's corner, in client pixels.
    corner: (f64, f64),
}

impl Light {
    fn of(frame: &Frame<'_>, rect: Rect) -> Option<Self> {
        let area = frame.client_area(rect).filter(|a| a.width > 1 && a.height > 1)?;
        let values = frame.pixels(area).map(|p| f32::from(brightest(p))).collect();
        Some(Self { values, area, corner: (f64::from(rect.left), f64::from(rect.top)) })
    }

    fn at(&self, x: f64, y: f64) -> f32 {
        let clamp = |v: f64, start: f64, len: usize| (v - 0.5 - start).clamp(0.0, len as f64 - 1.001);
        let (x, y) = (clamp(x, self.corner.0, self.area.width), clamp(y, self.corner.1, self.area.height));
        let (left, top) = (x as usize, y as usize);
        let (fx, fy) = ((x - left as f64) as f32, (y - top as f64) as f32);
        let value = |x: usize, y: usize| self.values[y * self.area.width + x];
        (value(left, top) * (1.0 - fx) + value(left + 1, top) * fx) * (1.0 - fy)
            + (value(left, top + 1) * (1.0 - fx) + value(left + 1, top + 1) * fx) * fy
    }

    fn mean(&self, x: f64, y: f64, half: f64) -> f32 {
        let steps = [-0.8, -0.4, 0.0, 0.4, 0.8];
        let sum: f32 = steps.iter().flat_map(|dy| steps.map(|dx| self.at(x + dx * half, y + dy * half))).sum();
        sum / 25.0
    }
}

/// The icon's grid around a center, with contrast normalized to length 1.
fn cells(light: &Light, x: f64, y: f64, half: f64, over: usize) -> Option<[f32; CELLS]> {
    let step = 2.0 * half / (GRID * over) as f64;
    let mut out = [0.0; CELLS];
    for (cell, (row, col)) in out.iter_mut().zip(ROWS.flat_map(|row| COLS.map(move |col| (row, col)))) {
        for i in 0..over * over {
            let dx = ((col * over + i % over) as f64 + 0.5) * step - half;
            let dy = ((row * over + i / over) as f64 + 0.5) * step - half;
            *cell += light.at(x + dx, y + dy);
        }
        *cell /= (over * over) as f32;
    }
    let mean = out.iter().sum::<f32>() / CELLS as f32;
    let norm = out.iter().map(|v| (v - mean).powi(2)).sum::<f32>().sqrt();
    (norm > 1.0).then(|| out.map(|v| (v - mean) / norm))
}

/// The rarity, from the tint of the brightest pixels.
fn color(frame: &Frame<'_>, area: Area) -> Option<FrameColor> {
    let peak = u32::from(frame.pixels(area).map(brightest).max()?);
    let (mut sum, mut count) = ([0_u32; 3], 0_u32);
    for pixel in frame.pixels(area).filter(|p| u32::from(brightest(*p)) * 5 > peak * 3) {
        sum.iter_mut().zip(pixel).for_each(|(s, v)| *s += u32::from(v));
        count += 1;
    }
    let [r, g, b] = sum.map(|s| f64::from(s) / f64::from(count.max(1)));
    Some(if r > b * 1.1 {
        FrameColor::Gold
    } else if r.min(b) > g * 1.04 {
        FrameColor::Prismatic
    } else {
        FrameColor::Silver
    })
}

/// Where things are, in client pixels.
#[derive(Clone, Copy)]
struct Place {
    scale: f64,
    side: usize,
    player: usize,
}

impl Place {
    fn slot(self, slot: usize) -> (f64, f64) {
        let (x, y) = COLUMNS[self.side];
        let x = x + (slot % 3) as f64 * SLOT_PITCH.0;
        let y = y + self.player as f64 * PLAYER_PITCH + (slot / 3) as f64 * SLOT_PITCH.1;
        (x * self.scale, y * self.scale)
    }

    /// The part of a slot that its icon fills, above the stars.
    fn inside(self, frame: &Frame<'_>, slot: usize) -> Option<Area> {
        let ((x, y), s) = (self.slot(slot), self.scale);
        let at = |v: f64| v.round() as i32;
        frame.client_area(Rect::new(at(x - 14.0 * s), at(y - 14.0 * s), at(x + 14.0 * s), at(y + 8.0 * s)))
    }

    /// A box given by its offsets from the first slot's center.
    fn area(self, frame: &Frame<'_>, left: f64, top: f64, right: f64, bottom: f64) -> Option<Area> {
        let (x, y) = self.slot(0);
        let at = |v: f64, offset: f64| (v + offset * self.scale).round() as i32;
        frame.client_area(Rect::new(at(x, left), at(y, top), at(x, right), at(y, bottom)))
    }
}

pub fn inspect(frame: &Frame<'_>, icons: &[Icon], cursor: Option<(i32, i32)>) -> Option<Board> {
    if !frame.client().has_measured_hud() {
        return None;
    }
    let scale = f64::from(frame.client().height) / MEASURED_HEIGHT;
    let mut rows = Vec::new();
    let mut under = None;
    for place in (0..2).flat_map(|side| (0..PLAYERS).map(move |player| Place { scale, side, player })) {
        if !uncovered(frame, place) {
            continue;
        }
        // The player's name is looked at for its color alone. Those of the dead are red.
        let own = place.area(frame, -18.0, -140.0, 280.0, -120.0).is_some_and(|area| {
            frame.pixels(area).filter(|[r, g, b]| *r > 150 && *g > 100 && r.saturating_sub(*b) > 80).count() >= 12
        });
        let champion = place
            .area(frame, -22.0, -118.0, 250.0, -96.0)
            .and_then(|area| Title::new(area.width, area.height, frame.copy_rgb(area)).ok())?;
        let slots = (0..SLOTS).map(|slot| read(frame, place, slot, icons)).collect::<Option<Vec<_>>>()?;
        under = under.or_else(|| {
            let (x, y) = cursor?;
            let half = 22.0 * scale;
            (0..SLOTS)
                .find(|slot| {
                    let (cx, cy) = place.slot(*slot);
                    (f64::from(x) - cx).abs() <= half && (f64::from(y) - cy).abs() <= half
                })
                .map(|slot| (rows.len(), slot))
        });
        rows.push(Row { champion, own, slots });
    }
    if rows.is_empty() {
        return None;
    }
    // The cursor is golden too: over another name, neither one can be told to be the player's.
    if rows.iter().filter(|row| row.own).count() > 1 {
        rows.iter_mut().for_each(|row| row.own = false);
    }
    let hovered = under.and_then(|(row, slot)| Some((row, slot, tooltip(frame, scale)?)));
    Some(Board { rows, hovered })
}

/// The gaps around the six slots show the panel: no tooltip is over them.
fn uncovered(frame: &Frame<'_>, place: Place) -> bool {
    let (left, top) = place.slot(0);
    let gap = |dx: f64, dy: f64| {
        let at = (left + dx * place.scale, top + dy * place.scale);
        frame.client_rgb(at.0 as i32, at.1 as i32).is_some_and(|p| near(p, CELL, 10))
    };
    let between = [25.8, 77.4].into_iter().all(|x| [-12.0, 0.0, 12.0, 40.6, 52.6, 64.6].into_iter().all(|y| gap(x, y)));
    between && [0.0, 51.6, 103.2].into_iter().all(|x| gap(x, 26.3))
}

/// What a slot holds. None when it is no slot at all.
fn read(frame: &Frame<'_>, place: Place, slot: usize, icons: &[Icon]) -> Option<Slot> {
    let (x, y) = place.slot(slot);
    let s = place.scale;
    let glyph = place.inside(frame, slot)?;
    if frame.pixels(glyph).map(brightest).max()? < 60 {
        return plain(frame, glyph, HOLE).then_some(Slot::Empty);
    }
    let at = |v: f64| v.round() as i32;
    let light = Light::of(frame, Rect::new(at(x - 24.0 * s), at(y - 24.0 * s), at(x + 24.0 * s), at(y + 24.0 * s)))?;
    let stars = stars(&light, x, y, s);
    let color = color(frame, glyph)?;
    // Where the icon sits on average; the few best there are then aligned to half a pixel.
    let score = |icon: &Icon, seen: &[f32; CELLS]| {
        icon.cells.iter().zip(seen).map(|(a, b)| f32::from(*a) * b).sum::<f32>() / NORM
    };
    let Some(first) = cells(&light, x, y + 0.5 * s, 20.0 * s, 2) else { return Some(Slot::Unread) };
    let mut found: Vec<(usize, f32)> = icons
        .iter()
        .enumerate()
        .filter(|(_, icon)| icon.color == color)
        .map(|(index, icon)| (index, score(icon, &first)))
        .collect();
    found.sort_by(|a, b| b.1.total_cmp(&a.1));
    found.truncate(12);
    for i in 0..25 {
        let (dx, dy) = (f64::from(i % 5 - 2) * 0.5, f64::from(i / 5 - 1) * 0.5);
        if let Some(seen) = cells(&light, x + dx * s, y + dy * s, 20.0 * s, 2) {
            for (index, best) in &mut found {
                *best = best.max(score(&icons[*index], &seen));
            }
        }
    }
    let top = found.iter().map(|(_, score)| *score).fold(0.0, f32::max);
    if top < SAME {
        return Some(Slot::Unread);
    }
    let mut alike: Vec<usize> = found.iter().filter(|(_, score)| *score >= top - TIE).map(|(i, _)| *i).collect();
    alike.sort_unstable();
    Some(Slot::Seen { icons: alike, stars })
}

/// One, two or three stars, centered under the icon.
fn stars(light: &Light, x: f64, y: f64, scale: f64) -> Option<u8> {
    let at = |dx: f64| light.mean(x + dx * scale, y + 15.6 * scale, 2.6 * scale);
    let lit = |on: &[f64], off: &[f64]| {
        on.iter().map(|dx| at(*dx)).fold(f32::INFINITY, f32::min) - off.iter().map(|dx| at(*dx)).fold(0.0, f32::max)
    };
    let counts = [
        (1, lit(&[0.0], &[-11.0, -5.5, 5.5, 11.0])),
        (2, lit(&[-5.5, 5.5], &[0.0, -11.0, 11.0])),
        (3, lit(&[-11.0, 0.0, 11.0], &[-5.5, 5.5])),
    ];
    counts.into_iter().max_by(|a, b| a.1.total_cmp(&b.1)).filter(|(_, score)| *score > 40.0).map(|(count, _)| count)
}

/// The name on the tooltip, found by the gold edge across its top.
fn tooltip(frame: &Frame<'_>, scale: f64) -> Option<Title> {
    let across: Vec<i32> = (0..10).map(|i| ((840.0 + f64::from(i) * 97.0) * scale) as i32).collect();
    let line = |y: i32, color: [u8; 3], tolerance: u8| {
        across.iter().all(|x| frame.client_rgb(*x, y).is_some_and(|p| near(p, color, tolerance)))
    };
    let region = crate::scaled(REGION, frame.client());
    let body = (8.0 * scale) as i32;
    let top = (region.top..region.bottom).find(|y| line(*y, TOOLTIP_EDGE, 36) && line(*y + body, TOOLTIP_BODY, 10))?;
    let at = |v: f64| (v * scale).round() as i32;
    let area = frame.client_area(Rect::new(at(900.0), top + at(14.0), at(1700.0), top + at(48.0)))?;
    Title::new(area.width, area.height, frame.copy_rgb(area)).ok()
}
