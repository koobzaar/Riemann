//! Regenerate `crates/core/src/arena/board.json` from a directory of the augments' icon files
//! (CommunityDragon), named by augment id. Icons drawn alike share one entry.
use riemann_testdata::flattened;
use riemann_vision::{Frame, FrameColor, Layout, Size, board::Icon};
use std::{env, fs, io};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::args_os().nth(1).ok_or("expected the icon directory")?;
    let mut files: Vec<_> = fs::read_dir(path)?.collect::<Result<_, _>>()?;
    files.sort_by_key(|f| f.file_name());
    let mut icons: Vec<(Icon, Vec<String>)> = Vec::new();
    for file in files {
        let file = file.path().canonicalize()?;
        if file.extension().and_then(|s| s.to_str()) != Some("png") {
            continue;
        }
        let id = file.file_stem().and_then(|s| s.to_str()).ok_or("expected an augment id")?.to_owned();
        let image = flattened(file.to_str().ok_or("non Unicode path")?);
        let size = Size::new(u32::try_from(image.width)?, u32::try_from(image.height)?);
        let frame = Frame::new(&image.rgb, image.width, image.height, Layout::Rgb, size, (0, 0))?;
        let icon = Icon::of_file(&frame).ok_or("empty icon")?;
        match icons.iter_mut().find(|(known, _)| *known == icon) {
            Some((_, ids)) => ids.push(id),
            None => icons.push((icon, vec![id])),
        }
    }
    let entries: Vec<_> = icons
        .into_iter()
        .map(|(icon, ids)| {
            let color = match icon.color {
                FrameColor::Silver => "silver",
                FrameColor::Gold => "gold",
                FrameColor::Prismatic => "prismatic",
            };
            (ids, color, icon.cells)
        })
        .collect();
    serde_json::to_writer(io::stdout().lock(), &entries)?;
    Ok(())
}
