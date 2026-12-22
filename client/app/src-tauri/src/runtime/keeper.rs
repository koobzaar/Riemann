//! The match being played, in `match.json` beside the settings: the app goes on with it after a
//! restart.

use std::{io, path::Path};

use riemann_core::engine::Kept;

use super::slot::Slot;
use crate::files;

/// An Arena match late in its game is a few kilobytes.
const MAX_BYTES: u64 = 64 * 1024;

/// A file that cannot be read costs the picks of one match, never the start of the app.
pub fn load(path: &Path) -> Option<Kept> {
    let read = files::read(path, MAX_BYTES)
        .and_then(|text| text.map(|text| serde_json::from_str(&text).map_err(io::Error::from)).transpose());
    read.unwrap_or_else(|error| {
        log::warn!("{}: {error}", path.display());
        None
    })
}

/// Saves the newest match handed over. Runs for the life of the app.
pub fn save_all(path: &Path, matches: &Slot<Box<Kept>>) {
    loop {
        if let Err(error) = save(path, &matches.take()) {
            log::warn!("{}: {error}", path.display());
        }
    }
}

fn save(path: &Path, kept: &Kept) -> io::Result<()> {
    files::replace(path, &serde_json::to_string(kept)?)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn a_match_is_read_back_as_it_was_saved_and_a_broken_file_is_no_match() {
        let folder = std::env::temp_dir().join(format!("riemann-match-{}", std::process::id()));
        let path = folder.join("match.json");
        assert_eq!(load(&path), None, "the first start");
        let kept: Kept = serde_json::from_str(
            r#"{"mode": "aram_mayhem", "champion": "kogmaw", "began": 1797903190.5,
                "picks": {"chosen": ["tank_engine"], "selected_core_build": ["rod_of_ages"]}, "arena": null}"#,
        )
        .expect("a match");
        save(&path, &kept).expect("saved");
        let read = load(&path);
        fs::write(&path, r#"{"mode": "aram_mayhem", "champ"#).expect("cut short");
        let broken = load(&path);
        fs::remove_dir_all(&folder).expect("removed");
        assert_eq!(read, Some(kept));
        assert_eq!(broken, None);
    }
}
