//! Regenerate compact visual references from a directory of CommunityDragon PNGs.
//! Use lowercase champion aliases for portraits and the original team/stage file names.
use riemann_testdata::recorded_frame;
use riemann_vision::{Frame, Layout, REFERENCE, hud::Icon};
use std::{collections::BTreeMap, env, fs, io};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::args_os().nth(1).ok_or("expected the reference directory")?;
    let mut icons = BTreeMap::new();
    for entry in fs::read_dir(path)? {
        let file = entry?.path().canonicalize()?;
        if file.extension().and_then(|s| s.to_str()) != Some("png") {
            continue;
        }
        let name = file.file_stem().and_then(|s| s.to_str()).ok_or("expected an icon name")?;
        let image = recorded_frame(file.to_str().ok_or("non Unicode path")?);
        let frame = Frame::new(&image.rgb, image.width, image.height, Layout::Rgb, REFERENCE, (0, 0))?;
        let (w, h) = (image.width as f64, image.height as f64);
        let icon = Icon::read(&frame, w / 2.0, h / 2.0, w.min(h)).ok_or("empty icon")?;
        icons.insert(name.to_owned(), icon.0.to_vec());
    }
    serde_json::to_writer(io::stdout().lock(), &icons)?;
    Ok(())
}
