//! The game poller and the backend health check: each blocks on its source on its own thread.

use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, SyncSender},
    },
    thread,
    time::{Duration, Instant},
};

use riemann_core::{
    engine::Event,
    source::{Backend, GameSource},
};

/// Reads the Live Client every second in a match (an outage then ends at the first good
/// read), every two seconds otherwise. Runs until the engine is gone.
pub fn poll_game(mut source: Box<dyn GameSource>, in_match: &AtomicBool, events: &SyncSender<Event>) {
    loop {
        let started = Instant::now();
        if events.send(Event::Game(source.read())).is_err() {
            return;
        }
        let every = if in_match.load(Ordering::Acquire) { Duration::from_secs(1) } else { Duration::from_secs(2) };
        thread::sleep(every.saturating_sub(started.elapsed()));
    }
}

/// Answers each request with what the backend says of its data (`None`: it did not answer).
pub fn check_health(backend: &dyn Backend, requests: &Receiver<()>, events: &SyncSender<Event>) {
    while requests.recv().is_ok() {
        if events.send(Event::Health(backend.health().ok())).is_err() {
            return;
        }
    }
}
