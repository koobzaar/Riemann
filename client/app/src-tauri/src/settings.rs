//! The player's settings, in `%LOCALAPPDATA%\Riemann\settings.json`. Every field has a default,
//! so a missing file, or one written by an older version, still loads.

use std::{
    fs, io,
    io::Read,
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
};

use riemann_core::view::DesignPoint;
use riemann_sources::GameInput;
use serde::{Deserialize, Serialize};

/// A build for players of a hosted backend sets `RIEMANN_DEFAULT_BACKEND` to its address.
pub const DEFAULT_BACKEND: &str = match option_env!("RIEMANN_DEFAULT_BACKEND") {
    Some(url) => url,
    None => "http://127.0.0.1:8000",
};
/// A settings file is a few hundred bytes; anything past this is not one.
const MAX_BYTES: u64 = 64 * 1024;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub backend: String,
    /// Sent as `X-Riemann-Key` to a hosted backend; empty for one on this machine.
    pub backend_key: String,
    /// A locale code (`pt_br`); empty follows the Windows display language.
    pub locale: String,
    pub game: GameInput,
    pub overlay: bool,
    /// Where the player dragged the Build bar; `None` keeps the default spot.
    pub bar: Option<DesignPoint>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            backend: DEFAULT_BACKEND.into(),
            backend_key: String::new(),
            locale: String::new(),
            game: GameInput::Live,
            overlay: true,
            bar: None,
        }
    }
}

impl Settings {
    /// Values a hand-edited or damaged file can hold that the app cannot use go back to their
    /// defaults.
    fn usable(self) -> Self {
        Self {
            backend: backend_url(&self.backend).unwrap_or_else(|| DEFAULT_BACKEND.into()),
            bar: self.bar.and_then(DesignPoint::on_stage),
            ..self
        }
    }
}

/// An `http`/`https` base address the client can append its paths to, without the trailing
/// slash; `None` for anything else.
pub fn backend_url(raw: &str) -> Option<String> {
    let (scheme, rest) = raw.trim().trim_end_matches('/').split_once("://")?;
    let scheme = ["http", "https"].into_iter().find(|known| scheme.eq_ignore_ascii_case(known))?;
    let authority = rest.split('/').next().unwrap_or_default();
    let breaks_paths = |c: char| c.is_whitespace() || matches!(c, '?' | '#' | '@' | '\\');
    (valid_authority(authority) && !rest.contains(breaks_paths)).then(|| format!("{scheme}://{rest}"))
}

/// `host[:port]`: a DNS name or IPv4 address, or a bracketed IPv6 one, and a nonzero port.
fn valid_authority(authority: &str) -> bool {
    let (host, port) = match authority.rsplit_once(':') {
        Some((host, port)) if !port.contains(']') => (host, Some(port)),
        _ => (authority, None),
    };
    let port_ok = port.is_none_or(|port| port.parse::<u16>().is_ok_and(|port| port != 0));
    let host_ok = match host.strip_prefix('[').and_then(|v6| v6.strip_suffix(']')) {
        Some(v6) => v6.parse::<std::net::Ipv6Addr>().is_ok(),
        None => host
            .split('.')
            .all(|label| !label.is_empty() && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')),
    };
    port_ok && host_ok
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
    let folder = std::env::var_os("LOCALAPPDATA").filter(|folder| !folder.is_empty());
    match folder {
        Some(folder) => at(Path::new(&folder).join("Riemann").join("settings.json")),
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
    let io_error = |source| SettingsError::Io { path: path.to_owned(), source };
    let file = match fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Settings::default()),
        Err(source) => return Err(io_error(source)),
    };
    let mut text = String::new();
    file.take(MAX_BYTES + 1).read_to_string(&mut text).map_err(io_error)?;
    if text.len() as u64 > MAX_BYTES {
        return Err(SettingsError::TooLarge { path: path.to_owned() });
    }
    serde_json::from_str(&text).map_err(|source| SettingsError::Malformed { path: path.to_owned(), source })
}

impl Saver {
    /// A change that cannot be saved still holds for this session; the error says it will not
    /// survive a restart.
    pub fn save(&mut self, settings: &Settings) -> Result<(), SettingsError> {
        let path = self.path.as_deref().ok_or(SettingsError::NoFolder)?;
        let io_error = |source| SettingsError::Io { path: path.to_owned(), source };
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder).map_err(io_error)?;
        }
        let text = serde_json::to_string_pretty(settings).map_err(|e| io_error(io::Error::other(e)))?;
        // A sibling renamed over the old file: a crash mid-write never leaves a truncated one.
        // Named per process, so a second instance never writes into this one's.
        let temporary = path.with_extension(format!("json.{}.tmp", std::process::id()));
        let written = fs::write(&temporary, text).and_then(|()| fs::rename(&temporary, path));
        if let Err(error) = written {
            if let Err(cleanup) = fs::remove_file(&temporary)
                && cleanup.kind() != io::ErrorKind::NotFound
            {
                eprintln!("{}: {cleanup}", temporary.display());
            }
            return Err(io_error(error));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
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
        let changed = store.change(|s| s.bar = Some(DesignPoint { x: 40.0, y: 300.0 })).expect("a change");
        saver.save(&changed).expect("saved");
        assert!(store.change(|s| s.bar = Some(DesignPoint { x: 40.0, y: 300.0 })).is_none(), "nothing new");
        assert_eq!(at(scratch.file()).0.get().bar, Some(DesignPoint { x: 40.0, y: 300.0 }));

        // A file from a version that knew only some fields.
        fs::write(scratch.file(), r#"{ "backend": "https://riemann.example/", "overlay": false }"#).expect("written");
        let (store, _, error) = at(scratch.file());
        assert!(error.is_none());
        let settings = store.get();
        assert_eq!((settings.backend.as_str(), settings.overlay), ("https://riemann.example", false));
        assert_eq!(settings.game, GameInput::Live);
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
        fs::write(scratch.file(), r#"{ "backend": "ftp://x", "bar": { "x": -5.0, "y": 1e308 } }"#).expect("written");
        let settings = at(scratch.file()).0.get();
        assert_eq!(settings.backend, DEFAULT_BACKEND);
        assert_eq!(settings.bar, Some(DesignPoint { x: 0.0, y: riemann_core::view::DESIGN_WIDTH }));
    }

    #[test]
    fn a_backend_address_is_a_base_the_paths_append_to() {
        assert_eq!(backend_url(" HTTP://127.0.0.1:8000/ ").as_deref(), Some("http://127.0.0.1:8000"));
        assert_eq!(backend_url("https://riemann.example/api").as_deref(), Some("https://riemann.example/api"));
        assert_eq!(backend_url("http://[::1]:8000").as_deref(), Some("http://[::1]:8000"));
        assert_eq!(backend_url("http://localhost").as_deref(), Some("http://localhost"));
        let broken = [
            "http:// /bad",
            "http://host?q=1",
            "http://user@host",
            "http://",
            "ftp://host",
            "host:8000",
            "http://:8000",
            "http://host:",
            "http://host:0",
            "http://host:70000",
            "http://a..b",
            "http://[::1",
            "http://[nope]:80",
            "http://host:80:80",
        ];
        for broken in broken {
            assert_eq!(backend_url(broken), None, "{broken}");
        }
    }
}
