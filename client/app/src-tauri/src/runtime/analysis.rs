//! Analysis workers fed through a latest-wins slot: a new `Work` replaces one no worker has
//! started, and the engine never waits to hand work over.

use std::{
    panic::{AssertUnwindSafe, catch_unwind},
    sync::mpsc::SyncSender,
};

use riemann_core::{
    analysis::{AnalysisError, Analyzer, Work},
    engine::Event,
};

use super::slot::Slot;

/// One worker: runs work from `slot` until the engine is gone, answering each with
/// `Event::Analyzed`.
pub fn work(slot: &Slot<Box<Work>>, analyzer: &Analyzer, events: &SyncSender<Event>) {
    loop {
        let work = slot.take();
        // A match in a state nobody foresaw costs its analysis, not the overlay. What the
        // analyzer shares are caches behind locks, each written whole.
        let result = catch_unwind(AssertUnwindSafe(|| analyzer.run(&work))).unwrap_or(Err(AnalysisError::Panicked));
        if let Err(error) = &result
            && !matches!(error, AnalysisError::Stale)
        {
            log::warn!("{error}");
        }
        let result = result.map(Box::new);
        if events.send(Event::Analyzed(work.revision, result)).is_err() {
            return;
        }
    }
}

/// The answer for work that never ran (the engine counts every `Analyze`).
pub fn stale(work: &Work) -> Event {
    Event::Analyzed(work.revision, Err(AnalysisError::Stale))
}
