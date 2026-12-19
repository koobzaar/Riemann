//! Small contrast-normalized fingerprints for circular HUD icons and portraits.
use crate::{Frame, Rect, Title, frame::gray};

pub const SIDE: Rect = Rect::new(536, 30, 640, 322);
pub const TOP: Rect = Rect::new(294, 0, 346, 21);

/// Threshold relative to the brightest text because a modal dims the entire HUD.
pub fn digits(frame: &Frame<'_>, bounds: Rect) -> Option<Title> {
    let area = frame.area(bounds)?;
    let high = frame.pixels(area).map(gray).max()?;
    if high < 40 {
        return None;
    }
    let threshold = high / 2 + high / 12;
    let image = frame.pixels(area).flat_map(|p| [if gray(p) > threshold { 255 } else { 0 }; 3]).collect();
    Title::new(area.width, area.height, image).ok()
}

/// Cyan and red rings distinguish expanded portraits from a patch of the arena floor.
pub fn portrait_ring(frame: &Frame<'_>, x: f64, y: f64) -> bool {
    let (mut red, mut blue, mut gold) = (0, 0, 0);
    for (dx, dy) in [
        (1.0, 0.0),
        (-1.0, 0.0),
        (0.0, 1.0),
        (0.0, -1.0),
        (0.707, 0.707),
        (-0.707, 0.707),
        (0.707, -0.707),
        (-0.707, -0.707),
    ] {
        let mut crimson = false;
        let mut cyan = false;
        let mut yellow = false;
        for radius in [5.8, 6.1, 6.4, 6.7] {
            if let Some([r, g, b]) = frame.sample(x + dx * radius, y + dy * radius)
                && let Some(outer) = frame.sample(x + dx * 7.4, y + dy * 7.4)
                && r.max(g).max(b) > outer.into_iter().max().unwrap_or_default().saturating_add(12)
            {
                crimson |= r.saturating_sub(g) > 20 && r.saturating_sub(b) > 15;
                cyan |= b.saturating_sub(r) > 25 && g.saturating_sub(r) > 12;
                yellow |= r.saturating_sub(b) > 30 && g.saturating_sub(b) > 20;
            }
        }
        red += usize::from(crimson);
        blue += usize::from(cyan);
        gold += usize::from(yellow);
    }
    red.max(blue).max(gold) >= 4
}

/// Match a row by its current emblem, not its rank. A win can reorder the sidebar.
pub fn rows<'a>(frame: &Frame<'_>, emblems: &[(&'a str, &[i8])]) -> Vec<(&'a str, f64)> {
    let mut found = Vec::<(&str, f64, f32)>::new();
    for step in 80..620 {
        let y = f64::from(step) / 2.0;
        for diameter in [14.0, 15.0] {
            let Some(icon) = Icon::read(frame, 627.8, y, diameter) else {
                continue;
            };
            for &(name, reference) in emblems {
                let score = icon.similarity(reference);
                if score < 0.76 {
                    continue;
                }
                if let Some(last) = found.last_mut().filter(|last| y - last.1 < 12.0) {
                    if score > last.2 {
                        *last = (name, y, score);
                    }
                } else if found.len() < 16 {
                    found.push((name, y, score));
                }
            }
        }
    }
    found.into_iter().map(|(name, y, _)| (name, y)).collect()
}

/// Best reference near an expected HUD position. A similar runner-up is ambiguous.
pub fn identify<'a>(
    frame: &Frame<'_>,
    center: (f64, f64),
    diameter: f64,
    references: &[(&'a str, &[i8])],
) -> Option<&'a str> {
    let (x, y) = center;
    let samples = [(-0.3, 0.0), (0.0, 0.0), (0.3, 0.0), (0.0, -0.3), (0.0, 0.3)]
        .map(|(dx, dy)| Icon::read(frame, x + dx, y + dy, diameter));
    let mut best = (None, 0.0);
    let mut second = 0.0_f32;
    for &(key, template) in references {
        let score = samples.iter().flatten().map(|sample| sample.similarity(template)).fold(0.0_f32, f32::max);
        if score > best.1 {
            second = best.1;
            best = (Some(key), score);
        } else {
            second = second.max(score);
        }
    }
    best.0.filter(|_| best.1 > 0.78 && best.1 - second > 0.028)
}

const GRID: usize = 6;
const FEATURES: usize = GRID * GRID * 3;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Icon(pub [i8; FEATURES]);

impl Icon {
    /// Average four samples per patch, excluding the frame around the portrait.
    pub fn read(frame: &Frame<'_>, x: f64, y: f64, diameter: f64) -> Option<Self> {
        let step = diameter * 0.72 / GRID as f64;
        let mut raw = [0_f32; FEATURES];
        for (i, rgb) in raw.as_chunks_mut::<3>().0.iter_mut().enumerate() {
            let cx = x + ((i % GRID) as f64 - 2.5) * step;
            let cy = y + ((i / GRID) as f64 - 2.5) * step;
            for dx in [-0.25, 0.25] {
                for dy in [-0.25, 0.25] {
                    let pixel = frame.sample(cx + dx * step, cy + dy * step)?;
                    for (out, channel) in rgb.iter_mut().zip(pixel) {
                        *out += f32::from(channel);
                    }
                }
            }
        }
        let mean = raw.iter().sum::<f32>() / FEATURES as f32;
        let norm = raw.iter().map(|v| (v - mean).powi(2)).sum::<f32>().sqrt();
        if norm < 100.0 {
            return None;
        }
        Some(Self(raw.map(|v| ((v - mean) * 320.0 / norm).round() as i8)))
    }

    pub fn similarity(&self, template: &[i8]) -> f32 {
        let dot: i32 = self.0.iter().zip(template).map(|(&x, &y)| i32::from(x) * i32::from(y)).sum();
        dot as f32 / (320.0 * 320.0)
    }
}
