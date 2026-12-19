//! The image an OCR engine reads: black title text on white, enlarged, with a margin.

use std::collections::VecDeque;

use crate::{
    card::Title,
    frame::{FrameError, gray, image_bytes},
    panel::TITLE_TEXT,
};

/// An 8-bit grayscale image; `pixels` holds exactly `width` × `height` bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gray {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
}

impl Gray {
    /// A white image, as an OCR engine's warm-up input.
    pub fn blank(width: usize, height: usize) -> Result<Self, FrameError> {
        Ok(Self { width, height, pixels: vec![u8::MAX; image_bytes(width, height, 1)?] })
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }
}

const SCALE: usize = 2;
const MARGIN: usize = 10;

/// The title is the bright text (the signature threshold). Bright shapes touching the crop
/// edge are the tops of the tag pills below and a hovered card's glowing frame: they are
/// dropped unless nothing else is lit.
pub fn ocr_input(title: &Title) -> Gray {
    let (width, height) = (title.width(), title.height());
    let text: Vec<bool> = title.rgb().as_chunks::<3>().0.iter().map(|pixel| gray(*pixel) >= TITLE_TEXT).collect();
    let edge = touching_edge(&text, width, height);
    let inner: Vec<bool> = text.iter().zip(&edge).map(|(lit, touches)| *lit && !touches).collect();
    let text = if inner.iter().any(|lit| *lit) { inner } else { text };

    let out_width = width * SCALE + 2 * MARGIN;
    let out_height = height * SCALE + 2 * MARGIN;
    let mut pixels = vec![u8::MAX; out_width * out_height];
    for y in 0..height * SCALE {
        for x in 0..width * SCALE {
            if text[(y / SCALE) * width + x / SCALE] {
                pixels[(y + MARGIN) * out_width + x + MARGIN] = 0;
            }
        }
    }
    Gray { width: out_width, height: out_height, pixels }
}

/// Body text and dimmed scoreboard numbers have less contrast than titles.
pub fn small_text(title: &Title, threshold: u8, scale: usize) -> Gray {
    let scale = scale.clamp(2, 5);
    let width = title.width() * scale + 2 * MARGIN;
    let height = title.height() * scale + 2 * MARGIN;
    let mut pixels = vec![u8::MAX; width * height];
    for (i, pixel) in title.rgb().as_chunks::<3>().0.iter().enumerate() {
        if gray(*pixel) >= threshold {
            let x = MARGIN + i % title.width() * scale;
            let y = MARGIN + i / title.width() * scale;
            for row in y..y + scale {
                pixels[row * width + x..row * width + x + scale].fill(0);
            }
        }
    }
    Gray { width, height, pixels }
}

/// Windows OCR skips isolated two-digit labels. Read the scoreboard as a single line,
/// keeping a full digit of white space between teams and checking token count downstream.
pub fn score_input(titles: &[&Title]) -> Option<Gray> {
    let first = titles.first()?;
    let (w, h) = (first.width(), first.height());
    if titles.len() > 16 || titles.iter().any(|t| t.width() != w || t.height() != h) {
        return None;
    }
    let width = (w + 10) * titles.len();
    let mut rgb = vec![0; 3 * width * h];
    for (i, title) in titles.iter().enumerate() {
        for y in 0..h {
            let start = (y * width + i * (w + 10)) * 3;
            rgb[start..start + w * 3].copy_from_slice(&title.rgb()[y * w * 3..(y + 1) * w * 3]);
        }
    }
    Some(small_text(&Title::new(width, h, rgb).ok()?, 125, 3))
}

/// Lit pixels 4-connected to the crop's border (one flood fill, linear time).
fn touching_edge(lit: &[bool], width: usize, height: usize) -> Vec<bool> {
    let mut seen = vec![false; lit.len()];
    let mut queue = VecDeque::new();
    let border = (0..width)
        .flat_map(|x| [(x, 0), (x, height.saturating_sub(1))])
        .chain((0..height).flat_map(|y| [(0, y), (width.saturating_sub(1), y)]));
    for (x, y) in border {
        let index = y * width + x;
        if index < lit.len() && lit[index] && !seen[index] {
            seen[index] = true;
            queue.push_back((x, y));
        }
    }
    while let Some((x, y)) = queue.pop_front() {
        let neighbors = [
            x.checked_sub(1).map(|nx| (nx, y)),
            (x + 1 < width).then_some((x + 1, y)),
            y.checked_sub(1).map(|ny| (x, ny)),
            (y + 1 < height).then_some((x, y + 1)),
        ];
        for (nx, ny) in neighbors.into_iter().flatten() {
            let index = ny * width + nx;
            if lit[index] && !seen[index] {
                seen[index] = true;
                queue.push_back((nx, ny));
            }
        }
    }
    seen
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drops_shapes_touching_the_edge_but_keeps_text_and_lone_edges() {
        // 6x4: a bar on the bottom edge (a tag pill) and a 2x1 "letter" inside.
        let mut rgb = vec![0u8; 6 * 4 * 3];
        let mut light = |x: usize, y: usize| rgb[(y * 6 + x) * 3..][..3].copy_from_slice(&[255, 255, 255]);
        (0..6).for_each(|x| light(x, 3));
        light(2, 1);
        light(3, 1);
        let out = ocr_input(&Title::new(6, 4, rgb).expect("sized"));
        assert_eq!((out.width, out.height), (32, 28));
        let at = |x: usize, y: usize| out.pixels[(y * SCALE + MARGIN) * out.width + x * SCALE + MARGIN];
        assert_eq!(at(2, 1), 0, "the letter stays black");
        assert_eq!(at(0, 3), 255, "the edge bar is dropped");

        // Only an edge shape lit: it is all there is, so it stays.
        let only_edge: Vec<u8> =
            (0..4).flat_map(|y| (0..6).flat_map(move |_| [if y == 3 { 255 } else { 0 }; 3])).collect();
        let out = ocr_input(&Title::new(6, 4, only_edge).expect("sized"));
        assert_eq!(out.pixels[(3 * SCALE + MARGIN) * out.width + MARGIN], 0);
    }
}
