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
