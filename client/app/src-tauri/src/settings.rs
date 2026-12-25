//! The player's settings, in `%LOCALAPPDATA%\Riemann\settings.json`. Every field has a default,
//! so a missing file, or one written by an older version, still loads.

use std::{
    io,
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
};

use riemann_core::view::DesignPoint;
use riemann_sources::GameInput;
use serde::{Deserialize, Serialize};

use crate::files;

/// A settings file is a few hundred bytes; anything past this is not one.
const MAX_BYTES: u64 = 64 * 1024;

/// The colours of the overlay and of the controls window. A name this version does not know, from a newer one, is the default.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    Light,
    #[default]
    #[serde(other)]
    Dark,
}

/// Where the player put the blocks of the overlay, and how large they are.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Layout {
    /// The top left corner of the build, open or folded; `None` keeps the default spot.
    pub bar: Option<DesignPoint>,
    /// That of the details; `None` keeps them beside the shop.
    pub details: Option<DesignPoint>,
    /// The details stay open. Folded they show only for the item under the cursor.
    pub details_open: bool,
    /// Times the default size.
    pub size: f64,
}

impl Default for Layout {
    fn default() -> Self {
        Self { bar: None, details: None, details_open: false, size: 1.0 }
    }
}

impl Layout {
    /// A smaller text cannot be read and a larger block leaves no game to see. `SIZES` in
    /// ui/src/overlay/layout.ts has the same ends.
    pub fn usable(self) -> Self {
        Self {
            bar: self.bar.and_then(DesignPoint::on_stage),
            details: self.details.and_then(DesignPoint::on_stage),
            size: self.size.clamp(0.7, 1.6),
            ..self
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// A locale code (`pt_br`); empty follows the Windows display language.
    pub locale: String,
    pub game: GameInput,
    pub overlay: bool,
    pub theme: Theme,
    #[serde(flatten)]
    pub layout: Layout,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            locale: String::new(),
            game: GameInput::Live,
            overlay: true,
            theme: Theme::default(),
            layout: Layout::default(),
        }
    }
}

impl Settings {
    /// Values a hand-edited or damaged file can hold that the app cannot use go back to their
    /// defaults.
    fn usable(self) -> Self {
        Self { layout: self.layout.usable(), ..self }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    #[error("LOCALAPPDATA is not set: settings are not saved")]
    NoFolder,
    #[error("{path}: {source}")]
    Io { path: PathBuf, source: io::Error },
    #[error("{path} is not valid settings ({source}); defaults are used and the file is replaced on the next change")]
    Malformed { path: PathBuf, source: serde_json::Error },
    #[error("{path} is larger than settings can be; defaults are used and the file is replaced on the next change")]
    TooLarge { path: PathBuf },
}

/// The settings in force, for every thread to read.
#[derive(Debug, Default)]
pub struct Store {
    current: Mutex<Settings>,
}

impl Store {
    pub fn get(&self) -> Settings {
        self.current.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Applies `change`; the settings it made, or `None` when it changed nothing.
    pub fn change(&self, change: impl FnOnce(&mut Settings)) -> Option<Settings> {
        let mut current = self.current.lock().unwrap_or_else(PoisonError::into_inner);
        let mut next = current.clone();
        change(&mut next);
        (next != *current).then(|| {
            *current = next.clone();
            next
        })
    }
}

/// Writes the settings file. One owner, so two writes never interleave.
#[derive(Debug)]
pub struct Saver {
    path: Option<PathBuf>,
}

/// The saved settings (or the defaults, with the reason they could not be read) and their
/// file's writer.
pub fn open() -> (Store, Saver, Option<SettingsError>) {
    match files::folder() {
        Some(folder) => at(folder.join("settings.json")),
        None => (Store::default(), Saver { path: None }, Some(SettingsError::NoFolder)),
    }
}

fn at(path: PathBuf) -> (Store, Saver, Option<SettingsError>) {
    let (settings, error) = match load(&path) {
        Ok(settings) => (settings.usable(), None),
        Err(error) => (Settings::default(), Some(error)),
    };
    (Store { current: Mutex::new(settings) }, Saver { path: Some(path) }, error)
}

fn load(path: &Path) -> Result<Settings, SettingsError> {
    let text = match files::read(path, MAX_BYTES) {
        Ok(Some(text)) => text,
        Ok(None) => return Ok(Settings::default()),
        Err(error) if error.kind() == io::ErrorKind::FileTooLarge => {
            return Err(SettingsError::TooLarge { path: path.to_owned() });
        }
        Err(source) => return Err(SettingsError::Io { path: path.to_owned(), source }),
    };
    serde_json::from_str(&text).map_err(|source| SettingsError::Malformed { path: path.to_owned(), source })
}

impl Saver {
    /// A change that cannot be saved still holds for this session; the error says it will not
    /// survive a restart.
    pub fn save(&mut self, settings: &Settings) -> Result<(), SettingsError> {
        let path = self.path.as_deref().ok_or(SettingsError::NoFolder)?;
        serde_json::to_string_pretty(settings)
            .map_err(io::Error::from)
            .and_then(|text| files::replace(path, &text))
            .map_err(|source| SettingsError::Io { path: path.to_owned(), source })
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    /// A folder of its own under the temp dir, removed when the test ends.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let folder = std::env::temp_dir().join(format!("riemann-settings-{name}-{}", std::process::id()));
            remove(&folder);
            Self(folder)
        }

        fn file(&self) -> PathBuf {
            self.0.join("settings.json")
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            remove(&self.0);
        }
    }

    fn remove(folder: &Path) {
        if let Err(error) = fs::remove_dir_all(folder) {
            assert_eq!(error.kind(), io::ErrorKind::NotFound, "{}: {error}", folder.display());
        }
    }

    #[test]
    fn changes_survive_a_restart_and_old_files_keep_their_values() {
        let scratch = Scratch::new("restart");
        let (store, mut saver, error) = at(scratch.file());
        assert!(error.is_none(), "a missing file is the defaults");
        let layout = Layout { bar: Some(DesignPoint { x: 40.0, y: 300.0 }), size: 1.2, ..Layout::default() };
        let changed = store.change(|s| s.layout = layout).expect("a change");
        saver.save(&changed).expect("saved");
        assert!(store.change(|s| s.layout = layout).is_none(), "nothing new");
        assert_eq!(at(scratch.file()).0.get().layout, layout);

        // A file from an older version: a setting since gone, and none of the newer ones.
        let old = r#"{ "backend": "http://127.0.0.1:8000", "overlay": false, "bar": { "x": 40.0, "y": 300.0 } }"#;
        fs::write(scratch.file(), old).expect("written");
        let (store, _, error) = at(scratch.file());
        assert!(error.is_none());
        let settings = store.get();
        assert_eq!((settings.overlay, settings.game), (false, GameInput::Live));
        assert_eq!(settings.layout, Layout { size: 1.0, ..layout });
    }

    #[test]
    fn a_broken_or_oversized_file_loads_the_defaults_and_says_why() {
        let scratch = Scratch::new("broken");
        fs::create_dir_all(&scratch.0).expect("folder");
        fs::write(scratch.file(), "{ not json").expect("written");
        let (store, _, error) = at(scratch.file());
        assert!(matches!(error, Some(SettingsError::Malformed { .. })));
        assert_eq!(store.get(), Settings::default());

        fs::write(scratch.file(), " ".repeat(MAX_BYTES as usize + 1)).expect("written");
        assert!(matches!(at(scratch.file()).2, Some(SettingsError::TooLarge { .. })));
    }

    #[test]
    fn unusable_values_in_the_file_fall_back_to_their_defaults() {
        let scratch = Scratch::new("unusable");
        fs::create_dir_all(&scratch.0).expect("folder");
        let file = r#"{ "theme": "neon", "bar": { "x": -5.0, "y": 1e308 }, "size": 40 }"#;
        fs::write(scratch.file(), file).expect("written");
        let (store, _, error) = at(scratch.file());
        assert!(error.is_none());
        let settings = store.get();
        assert_eq!(settings.theme, Theme::Dark);
        let Layout { bar, size, .. } = settings.layout;
        assert_eq!(bar, Some(DesignPoint { x: 0.0, y: 1e308 }), "the page knows where its stage ends");
        assert_eq!(size, 1.6);
    }
}
