//! The runtime's outputs to the pages: each is kept, then emitted to its window, so a page that
//! loads (or reloads) late and asks for the latest with `snapshot` never misses one.

use std::{
    sync::{Arc, Mutex, PoisonError},
    time::{Duration, Instant},
};

use riemann_core::{engine::Controls, view::View};
use serde::Serialize;
use tauri::{AppHandle, Emitter};

use super::{CONTROLS, OVERLAY, info::Info};
use crate::runtime::{Ocr, Outputs};

/// A fault this soon after the start would most likely follow every start.
const SETTLED: Duration = Duration::from_secs(60);

/// Shared with the emits: a snapshot copies pointers, not views.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Snapshot {
    pub view: Option<Arc<View>>,
    pub controls: Option<Arc<Controls>>,
    pub info: Option<Arc<Info>>,
    pub ocr: Option<Arc<Ocr>>,
}

#[derive(Debug)]
pub struct Bridge {
    app: AppHandle,
    latest: Mutex<Snapshot>,
    started: Instant,
}

impl Bridge {
    pub fn new(app: AppHandle) -> Self {
        Self { app, latest: Mutex::default(), started: Instant::now() }
    }

    pub fn settled(&self) -> bool {
        self.started.elapsed() >= SETTLED
    }

    /// Starts the app again after a fault nothing in it can mend; right after a start it ends.
    pub fn recover(&self, fault: &str) {
        let again = self.settled();
        log::error!("{fault}: {}", if again { "starting again" } else { "too soon after the start to try again" });
        log::logger().flush();
        if again {
            self.app.request_restart();
        } else {
            self.app.exit(1);
        }
    }

    pub fn snapshot(&self) -> Snapshot {
        self.latest.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Both pages read the app's state (locale, Build bar spot, backend).
    pub fn set_info(&self, info: Info) {
        let info = self.keep(info, |latest| &mut latest.info);
        self.emit(OVERLAY, "info", &info);
        self.emit(CONTROLS, "info", &info);
    }

    /// Stores `value` as the latest of its kind; the lock is released before any emit.
    fn keep<T>(&self, value: T, slot: impl FnOnce(&mut Snapshot) -> &mut Option<Arc<T>>) -> Arc<T> {
        let value = Arc::new(value);
        *slot(&mut self.latest.lock().unwrap_or_else(PoisonError::into_inner)) = Some(Arc::clone(&value));
        value
    }

    fn emit(&self, window: &str, event: &str, payload: &impl Serialize) {
        // A page that is not loaded yet misses the event and reads the snapshot instead.
        if let Err(error) = self.app.emit_to(window, event, payload) {
            log::warn!("{event} to {window}: {error}");
        }
    }
}

impl Outputs for Arc<Bridge> {
    fn view(&self, view: View) {
        let view = self.keep(view, |latest| &mut latest.view);
        self.emit(OVERLAY, "view", &view);
    }

    fn controls(&self, controls: Controls) {
        let controls = self.keep(controls, |latest| &mut latest.controls);
        self.emit(CONTROLS, "controls", &controls);
    }

    fn ocr(&self, ocr: Ocr) {
        let ocr = self.keep(ocr, |latest| &mut latest.ocr);
        self.emit(CONTROLS, "ocr", &ocr);
    }

    fn broken(&self, thread: &str) {
        self.recover(&format!("the {thread} thread panicked"));
    }
}
