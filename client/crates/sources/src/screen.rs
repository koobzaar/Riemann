//! Screen pixels through GDI (`xcap`): a copy of just the requested region, joined from each
//! monitor it lies on (a game window can span two).

use riemann_core::source::{FrameSource, Pixels, SourceError};
use riemann_vision::{Layout, Rect};
use xcap::{Monitor, XCapError};

#[derive(Debug, Default)]
pub struct Screen;

fn unavailable(error: XCapError) -> SourceError {
    SourceError::Unavailable(format!("screen capture: {error}"))
}

/// `area`'s size, refused when empty or inverted: no capture can fill it.
fn size(area: Rect) -> Result<(u32, u32), SourceError> {
    let side = |n: i32| u32::try_from(n).ok().filter(|n| *n > 0);
    side(area.width())
        .zip(side(area.height()))
        .ok_or_else(|| SourceError::Invalid(format!("empty capture area {area:?}")))
}

/// `area`'s corner relative to the monitor at `origin`, as xcap takes it.
fn on_monitor(area: Rect, origin: (i32, i32)) -> Option<(u32, u32)> {
    let x = u32::try_from(area.left.checked_sub(origin.0)?).ok()?;
    let y = u32::try_from(area.top.checked_sub(origin.1)?).ok()?;
    Some((x, y))
}

fn bounds(monitor: &Monitor) -> Result<Rect, SourceError> {
    let (x, y) = (monitor.x().map_err(unavailable)?, monitor.y().map_err(unavailable)?);
    let side = |n: u32| i32::try_from(n).map_err(|_| SourceError::Invalid(format!("a monitor {n} px wide")));
    let (width, height) = (side(monitor.width().map_err(unavailable)?)?, side(monitor.height().map_err(unavailable)?)?);
    let far = |start: i32, length: i32| {
        start.checked_add(length).ok_or_else(|| SourceError::Invalid("monitor bounds".into()))
    };
    Ok(Rect::new(x, y, far(x, width)?, far(y, height)?))
}

fn overlap(a: Rect, b: Rect) -> Option<Rect> {
    let part = Rect::new(a.left.max(b.left), a.top.max(b.top), a.right.min(b.right), a.bottom.min(b.bottom));
    (part.width() > 0 && part.height() > 0).then_some(part)
}

/// `start..end` cut at every monitor edge inside it.
fn cuts(start: i32, end: i32, edges: impl Iterator<Item = i32>) -> Vec<i32> {
    let mut cuts: Vec<i32> = edges.filter(|edge| (start + 1..end).contains(edge)).chain([start, end]).collect();
    cuts.sort_unstable();
    cuts.dedup();
    cuts
}

/// `area` cut along the monitors' edges, each piece wholly on the first monitor listed that holds
/// it, so mirrored or overlapping monitors give every pixel once; `None` when some of `area` is
/// on no monitor (off screen).
fn pieces(area: Rect, monitors: &[Rect]) -> Option<Vec<(usize, Rect)>> {
    let xs = cuts(area.left, area.right, monitors.iter().flat_map(|m| [m.left, m.right]));
    let ys = cuts(area.top, area.bottom, monitors.iter().flat_map(|m| [m.top, m.bottom]));
    let mut parts = Vec::new();
    for y in ys.windows(2) {
        for x in xs.windows(2) {
            let cell = Rect::new(x[0], y[0], x[1], y[1]);
            let index = monitors.iter().position(|monitor| overlap(cell, *monitor) == Some(cell))?;
            parts.push((index, cell));
        }
    }
    Some(parts)
}

/// Copies an RGBA `part` of the screen into the RGBA image of `area`, `stride` pixels wide.
fn blit(into: &mut [u8], stride: usize, area: Rect, part: Rect, pixels: &[u8]) -> Option<()> {
    let at = |n: i32| usize::try_from(n).ok();
    let (left, top, width) = (at(part.left - area.left)?, at(part.top - area.top)?, at(part.width())? * 4);
    for (row, line) in pixels.chunks_exact(width).enumerate() {
        let start = ((top + row) * stride + left) * 4;
        into.get_mut(start..start + width)?.copy_from_slice(line);
    }
    Some(())
}

fn capture(monitor: &Monitor, origin: Rect, part: Rect) -> Result<Vec<u8>, SourceError> {
    let (width, height) = size(part)?;
    let (x, y) = on_monitor(part, (origin.left, origin.top))
        .ok_or_else(|| SourceError::Invalid(format!("{part:?} is not on its monitor")))?;
    let image = monitor.capture_region(x, y, width, height).map_err(unavailable)?;
    if (image.width(), image.height()) != (width, height) {
        return Err(SourceError::Invalid(format!(
            "captured {}x{}, asked {width}x{height}",
            image.width(),
            image.height()
        )));
    }
    Ok(image.into_raw())
}

impl FrameSource for Screen {
    fn grab(&mut self, area: Rect, into: &mut Pixels) -> Result<(), SourceError> {
        // Monitors are listed on every grab: the game window can move to another one.
        let (width, height) = size(area)?;
        let wide = |n: u32| usize::try_from(n).map_err(|_| SourceError::Invalid(format!("{n} px")));
        let (width, height) = (wide(width)?, wide(height)?);
        let monitors = Monitor::all().map_err(unavailable)?;
        let edges = monitors.iter().map(bounds).collect::<Result<Vec<_>, _>>()?;
        let parts = pieces(area, &edges)
            .ok_or_else(|| SourceError::Unavailable(format!("{area:?} is partly off the screens")))?;
        let data = match parts[..] {
            [(index, part)] => capture(&monitors[index], edges[index], part)?,
            _ => {
                let mut data = vec![0; width * height * 4];
                for (index, part) in parts {
                    let pixels = capture(&monitors[index], edges[index], part)?;
                    blit(&mut data, width, area, part, &pixels)
                        .ok_or_else(|| SourceError::Invalid(format!("{part:?} outside {area:?}")))?;
                }
                data
            }
        };
        *into = Pixels { width, height, layout: Layout::Rgba, data };
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mirrored_or_overlapping_monitors_give_each_pixel_once() {
        let area = Rect::new(0, 0, 20, 10);
        let mirrored = [Rect::new(0, 0, 1920, 1080), Rect::new(0, 0, 1920, 1080)];
        assert_eq!(pieces(area, &mirrored), Some(vec![(0, area)]), "fully visible on a mirrored pair");
        let half = [Rect::new(0, 0, 10, 10), Rect::new(0, 0, 10, 10)];
        assert_eq!(pieces(area, &half), None, "two copies of the left half leave the right off screen");
        let overlapping = [Rect::new(0, 0, 15, 10), Rect::new(5, 0, 30, 10)];
        assert_eq!(
            pieces(area, &overlapping),
            Some(vec![(0, Rect::new(0, 0, 5, 10)), (0, Rect::new(5, 0, 15, 10)), (1, Rect::new(15, 0, 20, 10))]),
        );
    }

    #[test]
    fn regions_map_onto_their_monitor() {
        // A second monitor left of the primary has negative coordinates.
        assert_eq!(on_monitor(Rect::new(-1600, 200, -1000, 260), (-1920, 0)), Some((320, 200)));
        assert_eq!(on_monitor(Rect::new(-5, 10, 20, 20), (0, 0)), None, "starts off the monitor");
        assert_eq!(on_monitor(Rect::new(i32::MIN, 0, 0, 1), (1, 0)), None, "overflow");
        for empty in [Rect::new(10, 10, 10, 20), Rect::new(20, 10, 10, 20), Rect::new(0, 20, 10, 10)] {
            assert!(matches!(size(empty), Err(SourceError::Invalid(_))), "{empty:?}");
        }
    }

    #[test]
    fn a_region_across_two_monitors_is_joined_from_both() {
        // Two 1080p monitors side by side; a 1920x1080 window centered on the seam.
        let monitors = [Rect::new(0, 0, 1920, 1080), Rect::new(1920, 0, 3840, 1080)];
        let area = Rect::new(1910, 100, 1930, 102);
        let parts = pieces(area, &monitors).expect("on screen");
        assert_eq!(parts, [(0, Rect::new(1910, 100, 1920, 102)), (1, Rect::new(1920, 100, 1930, 102))]);
        assert_eq!(pieces(Rect::new(3830, 0, 3850, 10), &monitors), None, "partly off the screens");

        let mut image = vec![0; 20 * 2 * 4];
        for (index, part) in parts {
            let shade = u8::try_from(index + 1).expect("two monitors");
            let pixels = vec![shade; usize::try_from(part.width() * part.height() * 4).expect("small")];
            blit(&mut image, 20, area, part, &pixels).expect("inside");
        }
        let row: Vec<u8> = image.as_chunks::<4>().0.iter().take(20).map(|pixel| pixel[0]).collect();
        assert_eq!(row, [[1; 10], [2; 10]].concat(), "left from the first monitor, right from the second");
        assert!(image.as_chunks::<4>().0.iter().skip(20).zip(row.iter()).all(|(pixel, shade)| pixel[0] == *shade));
    }

    #[test]
    fn grabs_a_region_of_the_primary_monitor() {
        let mut pixels = Pixels::default();
        Screen.grab(Rect::new(0, 0, 64, 8), &mut pixels).expect("a desktop to capture");
        assert_eq!((pixels.width, pixels.height, pixels.layout, pixels.data.len()), (64, 8, Layout::Rgba, 64 * 8 * 4));
    }
}
