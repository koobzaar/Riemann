use std::{
    sync::{
        atomic::{AtomicU32, Ordering},
        mpsc::{Receiver, SyncSender},
    },
    time::Duration,
};

use riemann_core::{i18n::Locale, source::SourceError};

use super::*;

const WAIT: Duration = Duration::from_secs(10);

/// What the app was told, in words.
#[derive(Clone)]
struct Told(SyncSender<String>);

impl Told {
    fn new() -> (Self, Receiver<String>) {
        let (told, heard) = mpsc::sync_channel(EVENT_CAPACITY);
        (Self(told), heard)
    }
}

impl Outputs for Told {
    fn view(&self, _: View) {}
    fn controls(&self, _: Controls) {}
    fn ocr(&self, ocr: Ocr) {
        let state = match ocr {
            Ocr::Loading { .. } => "loading",
            Ocr::Ready { .. } => "ready",
            Ocr::Failed { .. } => "failed",
        };
        self.0.send(state.into()).expect("heard");
    }
    fn broken(&self, thread: &str) {
        self.0.send(format!("{thread} broke")).expect("heard");
    }
}

#[test]
fn a_thread_that_panics_is_reported_and_one_that_ends_is_not() {
    let (told, heard) = Told::new();
    spawn("fine", &told, || {}).expect("a thread");
    spawn("engine", &told, || panic!("a bug, on purpose")).expect("a thread");
    drop(told);
    assert_eq!(heard.iter().collect::<Vec<_>>(), ["engine broke"]);
}

#[test]
fn a_title_reader_that_failed_to_load_is_loaded_again() {
    fn build(_: &str) -> Result<(Arc<dyn TitleReader>, Option<String>), SourceError> {
        static BUILT: AtomicU32 = AtomicU32::new(0);
        match BUILT.fetch_add(1, Ordering::Relaxed) {
            0 | 1 => Err(SourceError::Timeout),
            _ => Ok((Arc::new(NoReader("a reader".into())), None)),
        }
    }
    let (told, heard) = Told::new();
    let (events, received) = mpsc::sync_channel(EVENT_CAPACITY);
    let languages = Arc::new(slot::Slot::default());
    languages.put(Locale::get("pt_br"));
    let reader: Arc<Swap<dyn TitleReader>> = Arc::new(Swap::new(Arc::new(NoReader("loading".into()))));
    let reader_told = told.clone();
    spawn("ocr-load", &told, move || {
        reading::read_in(&languages, &reader, build, Duration::from_millis(20), &reader_told, &events);
    })
    .expect("a thread");
    assert!(matches!(received.recv_timeout(WAIT), Ok(Event::ReaderReady)));
    assert_eq!(heard.try_iter().collect::<Vec<_>>(), ["loading", "failed", "failed", "ready"]);
}
