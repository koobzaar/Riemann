//! The app's files, in `%LOCALAPPDATA%\Riemann`.

use std::{
    fs,
    io::{self, Read},
    path::{Path, PathBuf},
};

/// `None` when Windows names no local folder: nothing is saved then.
pub fn folder() -> Option<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA").filter(|folder| !folder.is_empty())?;
    Some(Path::new(&local).join("Riemann"))
}

/// The file's text, `None` without a file. More than `most` bytes are a `FileTooLarge` error.
pub fn read(path: &Path, most: u64) -> io::Result<Option<String>> {
    let file = match fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let mut text = String::new();
    file.take(most + 1).read_to_string(&mut text)?;
    if text.len() as u64 > most {
        return Err(io::ErrorKind::FileTooLarge.into());
    }
    Ok(Some(text))
}

/// Writes the whole file, with its folder.
pub fn replace(path: &Path, text: &str) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    // A sibling renamed over the old file: a crash mid-write never leaves a truncated one.
    // Named per process, so a second instance never writes into this one's.
    let temporary = path.with_extension(format!("json.{}.tmp", std::process::id()));
    fs::write(&temporary, text).and_then(|()| fs::rename(&temporary, path)).inspect_err(|_| {
        if let Err(cleanup) = fs::remove_file(&temporary)
            && cleanup.kind() != io::ErrorKind::NotFound
        {
            log::warn!("{}: {cleanup}", temporary.display());
        }
    })
}
