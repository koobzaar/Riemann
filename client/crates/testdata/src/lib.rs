//! Recorded data shared by the tests: frames captured in real matches (`recorded/`, see its
//! README).

#![forbid(unsafe_code)]

use std::{fs::File, io::BufReader, path::PathBuf};

/// An RGB image, rows top to bottom, 3 bytes per pixel.
#[derive(Debug, Clone)]
pub struct Image {
    pub width: usize,
    pub height: usize,
    pub rgb: Vec<u8>,
}

impl Image {
    /// Three quarters of the size (1440p to 1080p), each pixel the mean of what it covers.
    pub fn three_quarters(&self) -> Self {
        let (width, height) = (self.width / 4 * 3, self.height / 4 * 3);
        let mut rgb = Vec::with_capacity(width * height * 3);
        for y in 0..height {
            for x in 0..width {
                for channel in 0..3 {
                    let covered = (0..16).map(|i| {
                        let (row, col) = ((y * 4 + i / 4) / 3, (x * 4 + i % 4) / 3);
                        usize::from(self.rgb[(row * self.width + col) * 3 + channel])
                    });
                    // The mean of 16 bytes.
                    rgb.push((covered.sum::<usize>() / 16) as u8);
                }
            }
        }
        Self { width, height, rgb }
    }
}

impl Image {
    /// The same picture at another size, each pixel the mean of what it covers: what a client of
    /// another size would show, as far as a recording of one size can tell.
    pub fn resized(&self, width: usize, height: usize) -> Self {
        // Columns first, then rows.
        let mut wide = vec![0.0f32; width * self.height * 3];
        let columns = covered(self.width, width);
        for (row, out) in self.rgb.chunks_exact(self.width * 3).zip(wide.chunks_exact_mut(width * 3)) {
            for (out, column) in out.as_chunks_mut::<3>().0.iter_mut().zip(&columns) {
                for (pixel, share) in column {
                    for (channel, sum) in out.iter_mut().enumerate() {
                        *sum += f32::from(row[pixel * 3 + channel]) * share;
                    }
                }
            }
        }
        let mut rgb = Vec::with_capacity(width * height * 3);
        let mut sums = vec![0.0f32; width * 3];
        for rows in covered(self.height, height) {
            sums.fill(0.0);
            for (row, share) in rows {
                let row = &wide[row * width * 3..][..width * 3];
                for at in 0..sums.len() {
                    sums[at] += row[at] * share;
                }
            }
            // Means of bytes.
            rgb.extend(sums.iter().map(|sum| sum.round() as u8));
        }
        Self { width, height, rgb }
    }
}

/// The pixels of a row of `from` under each pixel of one of `to`, and the share of each in it.
fn covered(from: usize, to: usize) -> Vec<Vec<(usize, f32)>> {
    let step = from as f32 / to as f32;
    (0..to)
        .map(|at| {
            let (start, end) = (at as f32 * step, (at + 1) as f32 * step);
            let last = (end.ceil() as usize).clamp(1, from);
            ((start.floor() as usize).min(last - 1)..last)
                .map(|pixel| (pixel, (end.min((pixel + 1) as f32) - start.max(pixel as f32)).max(0.0) / step))
                .collect()
        })
        .collect()
}

/// A recorded frame by file name. Panics with the path when it is missing or not a PNG:
/// a test without its data must fail, not pass.
pub fn recorded_frame(name: &str) -> Image {
    read(name, |p| [p[0], p[1], p[2]])
}

/// The same, with a transparent image drawn over black.
pub fn flattened(name: &str) -> Image {
    read(name, |p| {
        let alpha = p.get(3).map_or(255, |a| u16::from(*a));
        // At most 255 * 255 / 255.
        [p[0], p[1], p[2]].map(|v| (u16::from(v) * alpha / 255) as u8)
    })
}

fn read(name: &str, pixel: impl Fn(&[u8]) -> [u8; 3]) -> Image {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("recorded").join(name);
    let file = File::open(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut decoder = png::Decoder::new(BufReader::new(file));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut buffer = vec![0; reader.output_buffer_size().expect("frame size fits in memory")];
    let info = reader.next_frame(&mut buffer).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    buffer.truncate(info.buffer_size());
    let channels = info.color_type.samples();
    let rgb = buffer.chunks_exact(channels).flat_map(pixel).collect();
    Image { width: info.width as usize, height: info.height as usize, rgb }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_resized_picture_keeps_what_it_shows() {
        // Left half black, right half of 200.
        let rgb: Vec<u8> = (0..4).flat_map(|_| (0..8).flat_map(|x| [if x < 4 { 0 } else { 200 }; 3])).collect();
        let picture = Image { width: 8, height: 4, rgb };
        assert_eq!(picture.resized(8, 4).rgb, picture.rgb);
        let reds = |image: &Image| image.rgb.as_chunks::<3>().0.iter().map(|pixel| pixel[0]).collect::<Vec<_>>();
        let small = picture.resized(4, 2);
        assert_eq!((small.width, small.height), (4, 2));
        assert_eq!(reds(&small), [0, 0, 200, 200, 0, 0, 200, 200]);
        assert_eq!(reds(&picture.resized(3, 1)), [0, 100, 200], "the middle covers both halves");
        let large = picture.resized(16, 8);
        assert!(large.rgb.as_chunks::<48>().0.iter().all(|row| row[..24] == [0; 24] && row[24..] == [200; 24]));
    }
}
