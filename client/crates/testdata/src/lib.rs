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

/// A recorded frame by file name. Panics with the path when it is missing or not a PNG:
/// a test without its data must fail, not pass.
pub fn recorded_frame(name: &str) -> Image {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("recorded").join(name);
    let file = File::open(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut decoder = png::Decoder::new(BufReader::new(file));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut buffer = vec![0; reader.output_buffer_size().expect("frame size fits in memory")];
    let info = reader.next_frame(&mut buffer).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    buffer.truncate(info.buffer_size());
    let channels = info.color_type.samples();
    let rgb = buffer.chunks_exact(channels).flat_map(|p| [p[0], p[1], p[2]]).collect();
    Image { width: info.width as usize, height: info.height as usize, rgb }
}
