//! The title reader follows the language the titles are in (the engine's `Reading`). Building
//! one includes a warm read, tens of milliseconds, so it runs on its own thread; languages
//! asked while it builds collapse into the newest.

use std::sync::{Arc, mpsc::SyncSender};

use riemann_core::{
    engine::Event,
    i18n::Locale,
    source::{SourceError, TitleReader},
};
use serde::Serialize;

use super::{NoReader, Outputs, Swap, slot::Slot};

/// Builds the reader for an OCR language (BCP-47); on success, the language another pack reads
/// with when that one is missing.
pub type BuildReader = fn(&str) -> Result<(Arc<dyn TitleReader>, Option<String>), SourceError>;

/// The title reader, for the controls window: `wanted` is the titles' OCR language.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Ocr {
    Loading {
        wanted: String,
    },
    /// `fallback`: the language read with instead, its pack being missing.
    Ready {
        wanted: String,
        fallback: Option<String>,
    },
    Failed {
        wanted: String,
        error: String,
    },
}

impl Ocr {
    fn wanted(&self) -> &str {
        match self {
            Self::Loading { wanted } | Self::Ready { wanted, .. } | Self::Failed { wanted, .. } => wanted,
        }
    }
}

/// Runs until the engine is gone. A failed build is not retried: a missing language pack
/// stays missing until the player adds it, and the next language asked builds anew.
pub fn read_in(
    languages: &Slot<Locale>,
    reader: &Swap<dyn TitleReader>,
    build: BuildReader,
    outputs: &impl Outputs,
    events: &SyncSender<Event>,
) {
    // The reader in use and what the controls were told of it.
    let mut loaded: Option<Ocr> = None;
    loop {
        let wanted = languages.take().meta().ocr_language.clone();
        if let Some(ocr) = loaded.as_ref().filter(|ocr| ocr.wanted() == wanted) {
            // Asked again after another language that never finished: say it is still loaded.
            outputs.ocr(ocr.clone());
            continue;
        }
        outputs.ocr(Ocr::Loading { wanted: wanted.clone() });
        let built = build(&wanted);
        // A newer language arrived while this one built: this one is out of date.
        if languages.pending() {
            continue;
        }
        match built {
            Ok((built, fallback)) => {
                reader.set(built);
                let ocr = Ocr::Ready { wanted, fallback };
                outputs.ocr(ocr.clone());
                loaded = Some(ocr);
                if events.send(Event::ReaderReady).is_err() {
                    return;
                }
            }
            Err(error) => {
                reader.set(Arc::new(NoReader(error.to_string())));
                outputs.ocr(Ocr::Failed { wanted, error: error.to_string() });
                loaded = None;
            }
        }
    }
}
