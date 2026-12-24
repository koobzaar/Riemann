//! Who started Riemann. The player sees its window, and so that it is on. After an update or a
//! fault it started itself, and must not get in the way of whatever the player is doing.

use std::{
    fs, io,
    path::Path,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};

use crate::files;

const FILE: &str = "restart.json";
const MAX_BYTES: u64 = 1024;
/// An installer takes seconds: an older note is from a restart that never came.
const VALID: Duration = Duration::from_secs(120);

/// How the controls window comes up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opening {
    Focused,
    Unfocused,
    Hidden,
}

/// Left by a Riemann about to start again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct Note {
    /// Seconds since 1970.
    at: u64,
    /// The controls window was open.
    open: bool,
}

impl Opening {
    fn of(note: Option<Note>, in_game: bool) -> Self {
        // A window over the game would take the player out of it.
        if in_game {
            return Self::Hidden;
        }
        match note {
            None => Self::Focused,
            Some(Note { open: true, .. }) => Self::Unfocused,
            Some(Note { open: false, .. }) => Self::Hidden,
        }
    }
}

/// Riemann is about to start itself again.
pub fn restarting(open: bool) {
    let Some(folder) = files::folder() else { return };
    let note = Note { at: now(), open };
    let left = serde_json::to_string(&note)
        .map_err(io::Error::from)
        .and_then(|text| files::replace(&folder.join(FILE), &text));
    if let Err(error) = left {
        log::warn!("{FILE}: {error}");
    }
}

/// It goes on after all.
pub fn stayed() {
    if let Some(folder) = files::folder() {
        forget(&folder.join(FILE));
    }
}

pub fn opening(in_game: bool) -> Opening {
    let note = files::folder().and_then(|folder| take(&folder.join(FILE), now()));
    Opening::of(note, in_game)
}

/// The note, once: the next start is another one. A note that cannot be read is none.
fn take(path: &Path, now: u64) -> Option<Note> {
    let text = files::read(path, MAX_BYTES).unwrap_or_else(|error| {
        log::warn!("{}: {error}", path.display());
        None
    });
    forget(path);
    let note: Note = serde_json::from_str(&text?).ok()?;
    now.checked_sub(note.at).is_some_and(|age| age <= VALID.as_secs()).then_some(note)
}

fn forget(path: &Path) {
    if let Err(error) = fs::remove_file(path)
        && error.kind() != io::ErrorKind::NotFound
    {
        log::warn!("{}: {error}", path.display());
    }
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_opens_for_the_player_and_after_a_restart_of_its_own_comes_back_as_it_was() {
        let note = |open| Some(Note { at: 0, open });
        assert_eq!(Opening::of(None, false), Opening::Focused);
        assert_eq!(Opening::of(note(true), false), Opening::Unfocused);
        assert_eq!(Opening::of(note(false), false), Opening::Hidden);
        assert_eq!(Opening::of(None, true), Opening::Hidden, "started from a match");
        assert_eq!(Opening::of(note(true), true), Opening::Hidden, "a fault in a match");
    }

    #[test]
    fn a_note_counts_once_and_only_for_the_restart_it_was_left_for() {
        let folder = std::env::temp_dir().join(format!("riemann-restart-{}", std::process::id()));
        let path = folder.join(FILE);
        let leave = |text: &str| files::replace(&path, text).expect("left");
        leave(r#"{"at": 1000, "open": true}"#);
        let first = take(&path, 1010);
        let second = take(&path, 1010);
        leave(r#"{"at": 1000, "open": true}"#);
        let late = take(&path, 1000 + VALID.as_secs() + 1);
        leave(r#"{"at": 1000"#);
        let broken = take(&path, 1010);
        fs::remove_dir_all(&folder).expect("removed");
        assert_eq!(first, Some(Note { at: 1000, open: true }));
        assert_eq!((second, late, broken), (None, None, None));
    }
}
