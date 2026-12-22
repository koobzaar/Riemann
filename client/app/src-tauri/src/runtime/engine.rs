//! The engine thread: the only owner of `Engine`. It turns events into effects and hands each
//! effect to its thread without waiting on any of them.

use std::{
    collections::VecDeque,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
        mpsc::{Receiver, RecvTimeoutError, SyncSender, TrySendError},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use riemann_core::{
    analysis::{Catalog, Work},
    engine::{Effect, Engine, Event, Kept},
    i18n::Locale,
};

use super::{Outputs, Shared, analysis, capture_thread::CaptureControl, slot::Slot};

/// Time-based rules (grace periods, retries, the 1 Hz health check) run at least this often.
const TICK: Duration = Duration::from_millis(100);

pub struct Wiring<O> {
    pub events: Receiver<Event>,
    pub slot: Arc<Slot<Box<Work>>>,
    pub languages: Arc<Slot<Locale>>,
    pub catalog: Arc<Catalog>,
    pub revision: Arc<AtomicU64>,
    pub health: SyncSender<u64>,
    pub capture: Arc<CaptureControl>,
    pub matches: Arc<Slot<Box<Kept>>>,
    pub shared: Arc<Shared>,
    pub outputs: O,
}

pub fn run<O: Outputs>(mut engine: Engine, wiring: Wiring<O>) {
    // The time of day, for what is saved to hold after a restart, but one that never steps when
    // Windows sets its clock.
    let began = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    let start = Instant::now();
    let mut status = String::new();
    // Answers the engine owes itself (work replaced before it started), handled first.
    let mut pending = VecDeque::new();
    loop {
        let event = match pending.pop_front() {
            Some(event) => event,
            None => match wiring.events.recv_timeout(TICK) {
                Ok(event) => event,
                Err(RecvTimeoutError::Timeout) => Event::Tick,
                Err(RecvTimeoutError::Disconnected) => return,
            },
        };
        let effects = engine.handle(event, (began + start.elapsed()).as_secs_f64());
        wiring.revision.store(engine.revision(), Ordering::Release);
        for effect in effects {
            match effect {
                Effect::ForgetCatalog => wiring.catalog.forget(),
                Effect::Analyze(work) => {
                    if let Some(replaced) = wiring.slot.put(work) {
                        pending.push_back(analysis::stale(&replaced));
                    }
                }
                Effect::CheckHealth(asked) => match wiring.health.try_send(asked) {
                    // The engine asks again once the check queued is answered.
                    Ok(()) | Err(TrySendError::Full(_)) => {}
                    Err(TrySendError::Disconnected(_)) => return,
                },
                Effect::Render(view) => {
                    wiring.shared.offer.store(!view.cards.is_empty(), Ordering::Release);
                    wiring.shared.shown.store(!view.is_empty(), Ordering::Release);
                    wiring.outputs.view(*view);
                }
                Effect::Controls(controls) => {
                    wiring.shared.in_match.store(controls.mode.is_some(), Ordering::Release);
                    if controls.status != status {
                        log::info!("{}", controls.status);
                        status.clone_from(&controls.status);
                    }
                    wiring.outputs.controls(controls);
                }
                Effect::Capture(order) => wiring.capture.set(order),
                Effect::Keep(kept) => {
                    wiring.matches.put(kept);
                }
                // A language not loaded yet is replaced: only the newest matters.
                Effect::Reading(language) => {
                    wiring.languages.put(language);
                }
            }
        }
    }
}
