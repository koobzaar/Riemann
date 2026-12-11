//! A match from a saved `allgamedata` JSON file, read again on every poll so editing the file
//! drives the overlay without a game.

use std::{fs::File, io::Read, path::PathBuf};

use riemann_core::{
    game::CritUnit,
    source::{GameSource, SourceError},
};

/// An `allgamedata` snapshot is tens of KB; a file this large is something else.
const MAX_BYTES: u64 = 10 << 20;

#[derive(Debug)]
pub(crate) struct FixtureGame {
    path: PathBuf,
}

impl FixtureGame {
    pub(crate) fn new(path: PathBuf) -> Self {
        Self { path }
    }

    fn bytes(&self) -> Result<Vec<u8>, SourceError> {
        let unavailable = |e: std::io::Error| SourceError::Unavailable(format!("{}: {e}", self.path.display()));
        let mut bytes = Vec::new();
        File::open(&self.path)
            .map_err(unavailable)?
            .take(MAX_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(unavailable)?;
        if bytes.len() as u64 > MAX_BYTES {
            return Err(SourceError::Invalid(format!("{} is larger than a match", self.path.display())));
        }
        Ok(bytes)
    }
}

impl GameSource for FixtureGame {
    fn read(&mut self) -> Result<serde_json::Value, SourceError> {
        let bytes = self.bytes()?;
        // Notepad saves with a byte order mark.
        let json = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&bytes);
        serde_json::from_slice(json).map_err(|e| SourceError::Invalid(format!("{}: {e}", self.path.display())))
    }

    /// Fixtures are recorded with crit chance in percent.
    fn crit_unit(&self) -> Option<CritUnit> {
        Some(CritUnit::Percent)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn a_fixture_edited_in_notepad_still_reads_and_a_broken_one_is_invalid() {
        let path = std::env::temp_dir().join(format!("riemann-fixture-{}.json", std::process::id()));
        fs::write(&path, b"\xEF\xBB\xBF{\"activePlayer\": {}}").expect("written");
        let mut game = FixtureGame::new(path.clone());
        assert!(game.read().is_ok_and(|v| v["activePlayer"].is_object()));
        fs::write(&path, b"{ not json").expect("written");
        assert!(matches!(game.read(), Err(SourceError::Invalid(_))));
        fs::remove_file(&path).expect("removed");
        assert!(matches!(game.read(), Err(SourceError::Unavailable(_))));
    }
}
