//! `riemann.log` in the app's folder: what went wrong and what was done about it. A release
//! build has no console, and a fault in a match is over before anyone can look.

use std::{
    error::Error,
    fs::{self, File, OpenOptions},
    io::{self, Write},
    panic,
    path::Path,
    sync::{
        atomic::{AtomicU32, Ordering},
        mpsc::{self, Receiver, SyncSender},
    },
    thread,
    time::Duration,
};

use log::{Level, LevelFilter, Log, Metadata, Record};

use crate::files;

/// Lines that wait for the disk.
const CAPACITY: usize = 256;
/// A full file is set aside, over the one set aside before.
const MAX_BYTES: u64 = 512 * 1024;
const FLUSH_WAIT: Duration = Duration::from_millis(500);

enum Entry {
    Line(String),
    Flush(SyncSender<()>),
}

struct LogFile {
    entries: SyncSender<Entry>,
    lost: AtomicU32,
}

impl Log for LogFile {
    /// What our crates say, and what went wrong in the others.
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        metadata.level() <= if metadata.target().starts_with("riemann") { Level::Info } else { Level::Warn }
    }

    /// Never waits for the disk: with the queue full the line is lost, and counted.
    fn log(&self, record: &Record<'_>) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let said = record.args().to_string().replace(['\r', '\n'], " ");
        let line = format!("{:<5} {}: {said}", record.level(), thread::current().name().unwrap_or("?"));
        if cfg!(debug_assertions) {
            eprintln!("{line}");
        }
        if self.entries.try_send(Entry::Line(line)).is_err() {
            self.lost.fetch_add(1, Ordering::Relaxed);
        }
    }

    fn flush(&self) {
        let lost = self.lost.swap(0, Ordering::Relaxed);
        if lost > 0 {
            log::warn!("{lost} lines were not written");
        }
        let (done, written) = mpsc::sync_channel(1);
        let asked = self.entries.try_send(Entry::Flush(done)).is_ok();
        if !asked || written.recv_timeout(FLUSH_WAIT).is_err() {
            eprintln!("the log was not written in time");
        }
    }
}

/// From here on `log` writes to the file, panics included. Without a folder nothing is logged.
pub fn start() -> Result<(), Box<dyn Error>> {
    let Some(folder) = files::folder() else { return Ok(()) };
    fs::create_dir_all(&folder)?;
    let path = folder.join("riemann.log");
    let (entries, received) = mpsc::sync_channel(CAPACITY);
    thread::Builder::new().name("log".into()).spawn(move || write_all(&path, &received))?;
    log::set_boxed_logger(Box::new(LogFile { entries, lost: AtomicU32::new(0) }))?;
    log::set_max_level(LevelFilter::Info);
    let print = panic::take_hook();
    panic::set_hook(Box::new(move |panic| {
        log::error!("{panic}");
        log::logger().flush();
        print(panic);
    }));
    Ok(())
}

/// The same line again (a backend that stays down) is counted, not written.
fn write_all(path: &Path, entries: &Receiver<Entry>) {
    let mut last = String::new();
    let mut again = 0u32;
    for entry in entries {
        let (line, done) = match entry {
            Entry::Line(line) if line == last => {
                again += 1;
                continue;
            }
            Entry::Line(line) => (Some(line), None),
            Entry::Flush(done) => (None, Some(done)),
        };
        let repeated = (again > 0).then(|| format!("      the same, {again} more"));
        again = 0;
        for text in repeated.iter().chain(&line) {
            if let Err(error) = append(path, text) {
                eprintln!("{}: {error}", path.display());
            }
        }
        if let Some(line) = line {
            last = line;
        }
        if let Some(done) = done
            && done.send(()).is_err()
        {
            eprintln!("nobody waited for the log");
        }
    }
}

fn append(path: &Path, text: &str) -> io::Result<()> {
    let open = || -> io::Result<File> { OpenOptions::new().create(true).append(true).open(path) };
    let mut file = open()?;
    if file.metadata()?.len() >= MAX_BYTES {
        drop(file);
        fs::rename(path, path.with_extension("old.log"))?;
        file = open()?;
    }
    let now = winsafe::GetLocalTime();
    let (date, time) = ((now.wYear, now.wMonth, now.wDay), (now.wHour, now.wMinute, now.wSecond));
    file.write_all(
        format!("{}-{:02}-{:02} {:02}:{:02}:{:02} {text}\r\n", date.0, date.1, date.2, time.0, time.1, time.2)
            .as_bytes(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_that_repeats_is_counted_and_a_full_file_is_set_aside() {
        let folder = std::env::temp_dir().join(format!("riemann-log-{}", std::process::id()));
        fs::create_dir_all(&folder).expect("a folder");
        let path = folder.join("riemann.log");
        fs::write(&path, " ".repeat(MAX_BYTES as usize)).expect("a full file");
        let (entries, received) = mpsc::sync_channel(CAPACITY);
        for line in ["timed out", "timed out", "timed out", "answered"] {
            entries.send(Entry::Line(line.into())).expect("open");
        }
        drop(entries);
        write_all(&path, &received);
        let written = fs::read_to_string(&path).expect("written");
        let old = fs::metadata(path.with_extension("old.log")).expect("set aside").len();
        fs::remove_dir_all(&folder).expect("removed");
        let said: Vec<&str> = written.lines().filter_map(|line| line.get(20..)).collect();
        assert_eq!(said, ["timed out", "      the same, 2 more", "answered"]);
        assert_eq!(old, MAX_BYTES);
    }
}
