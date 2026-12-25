//! The runtime: one thread per input, the analysis workers, and the engine thread that owns
//! all state. Threads talk only through the engine's bounded event channel and the few
//! shared values below.

mod analysis;
mod capture;
mod capture_thread;
mod engine;
mod inputs;
mod keeper;
mod reading;
mod slot;
mod swap;
#[cfg(test)]
mod tests;
mod tracker;

use std::{
    io,
    panic::{AssertUnwindSafe, catch_unwind},
    path::PathBuf,
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicBool, AtomicIsize, AtomicU64},
        mpsc::{self, SyncSender},
    },
    thread,
};

use riemann_core::{
    analysis::{Analyzer, Catalog},
    engine::{Controls, Engine, Event},
    source::{Backend, FrameSource, GameSource, TitleReader},
    view::{DesignPoint, DesignRect, View},
};
use riemann_vision::Rect;

pub use self::{
    keeper::load as load_match,
    reading::{BuildReader, Ocr},
    swap::{NoReader, Swap},
};
use crate::win::WindowId;

/// Room for a burst of events; senders wait when it is full, the engine drains it in
/// microseconds per event.
const EVENT_CAPACITY: usize = 256;
/// Up to two analyses run at once (`MAX_IN_FLIGHT` in the engine).
const WORKERS: usize = 2;

/// More regions than a page draws: the page is broken, and its regions are refused.
const MAX_REGIONS: usize = 64;

/// Where the runtime's outputs go: the two pages.
pub trait Outputs: Clone + Send + 'static {
    fn view(&self, view: View);
    fn controls(&self, controls: Controls);
    fn ocr(&self, ocr: Ocr);
    /// A thread died of a bug. The others would go on without it, for a player who sees nothing
    /// happen: the app must start again.
    fn broken(&self, thread: &str);
}

/// The overlay window, as the tracker drives it. Every call comes from the tracker thread.
pub trait Overlay: Send + Sync + 'static {
    fn id(&self) -> WindowId;
    /// The page loaded; until then nothing places it, and a reload makes it unready again.
    fn ready(&self) -> bool;
    /// Covers the game's client area (screen pixels) on top; `false` when it could not, to be
    /// tried again.
    fn place(&self, client: Rect) -> bool;
    /// Takes the mouse (a click on the Build bar) or lets it through to the game; `false`
    /// when the switch failed.
    fn interactive(&self, on: bool) -> bool;
    /// The cursor over a hover region, for hover cards; `None` outside them.
    fn cursor(&self, at: Option<DesignPoint>);
}

/// What the threads and the pages share outside the event channel.
#[derive(Debug, Default)]
pub struct Shared {
    /// The game window's `WindowId`, 0 when there is none.
    game: AtomicIsize,
    /// Something is drawn: the cursor matters.
    shown: AtomicBool,
    /// Cards are on offer: presses are watched.
    offer: AtomicBool,
    in_match: AtomicBool,
    regions: Mutex<Regions>,
    /// A block of the overlay is being dragged: the page keeps the mouse until the button is released.
    pub dragging: AtomicBool,
}

/// The overlay page's regions, in design px.
#[derive(Debug, Default)]
struct Regions {
    /// The page takes the mouse over these.
    clicks: Vec<DesignRect>,
    /// The page shows a hover card over these.
    hovers: Vec<DesignRect>,
}

#[derive(Debug, thiserror::Error)]
#[error("{0} regions, more than a page draws")]
pub struct TooManyRegions(usize);

impl Shared {
    pub fn set_regions(&self, clicks: Vec<DesignRect>, hovers: Vec<DesignRect>) -> Result<(), TooManyRegions> {
        let count = clicks.len().max(hovers.len());
        if count > MAX_REGIONS {
            return Err(TooManyRegions(count));
        }
        *self.regions.lock().unwrap_or_else(PoisonError::into_inner) = Regions { clicks, hovers };
        Ok(())
    }
}

pub struct Inputs {
    pub game: Box<dyn GameSource>,
    pub frames: Box<dyn FrameSource>,
    pub backend: Arc<dyn Backend>,
    pub reader: Arc<Swap<dyn TitleReader>>,
    pub build_reader: BuildReader,
    /// Where the match being played is saved.
    pub match_file: Option<PathBuf>,
}

/// The running threads' entry points for the shell.
#[derive(Debug, Clone)]
pub struct Runtime {
    pub events: SyncSender<Event>,
    pub shared: Arc<Shared>,
    pub catalog: Arc<Catalog>,
}

/// Starts a thread that the app cannot do without.
pub fn spawn(name: &str, outputs: &impl Outputs, job: impl FnOnce() + Send + 'static) -> io::Result<()> {
    let (thread, outputs) = (name.to_owned(), outputs.clone());
    let run = move || {
        if catch_unwind(AssertUnwindSafe(job)).is_err() {
            outputs.broken(&thread);
        }
    };
    thread::Builder::new().name(name.into()).spawn(run).map(drop)
}

pub fn start(engine: Engine, inputs: Inputs, outputs: impl Outputs, overlay: Arc<dyn Overlay>) -> io::Result<Runtime> {
    let (events, received) = mpsc::sync_channel(EVENT_CAPACITY);
    let (health, health_requests) = mpsc::sync_channel(1);
    let shared = Arc::new(Shared::default());
    let slot = Arc::new(slot::Slot::default());
    let languages = Arc::new(slot::Slot::default());
    let matches = Arc::new(slot::Slot::default());
    let capture = Arc::new(capture_thread::CaptureControl::default());
    let analyzer = Analyzer {
        backend: Arc::clone(&inputs.backend),
        reader: Arc::clone(&inputs.reader) as Arc<dyn TitleReader>,
        catalog: Arc::new(Catalog::default()),
        last_items: Arc::default(),
        last_decision: Arc::default(),
        revision: Arc::new(AtomicU64::new(engine.revision())),
    };

    let wiring = engine::Wiring {
        events: received,
        slot: Arc::clone(&slot),
        languages: Arc::clone(&languages),
        catalog: Arc::clone(&analyzer.catalog),
        revision: Arc::clone(&analyzer.revision),
        health,
        capture: Arc::clone(&capture),
        matches: Arc::clone(&matches),
        shared: Arc::clone(&shared),
        outputs: outputs.clone(),
    };
    let catalog = Arc::clone(&analyzer.catalog);
    spawn("engine", &outputs, move || engine::run(engine, wiring))?;
    for n in 0..WORKERS {
        let (slot, analyzer, events) = (Arc::clone(&slot), analyzer.clone(), events.clone());
        spawn(&format!("analysis-{n}"), &outputs, move || analysis::work(&slot, &analyzer, &events))?;
    }
    let (game, game_shared, game_events) = (inputs.game, Arc::clone(&shared), events.clone());
    spawn("game", &outputs, move || inputs::poll_game(game, &game_shared.in_match, &game_events))?;
    let (backend, health_events) = (inputs.backend, events.clone());
    spawn("health", &outputs, move || inputs::check_health(backend.as_ref(), &health_requests, &health_events))?;
    let (capture_shared, capture_events, overlay_id, frames) =
        (Arc::clone(&shared), events.clone(), overlay.id(), inputs.frames);
    spawn("capture", &outputs, move || {
        capture_thread::capture(&capture, &capture_shared, overlay_id, frames, &capture_events);
    })?;
    let (reader, build_reader, reader_events) = (inputs.reader, inputs.build_reader, events.clone());
    let reader_outputs = outputs.clone();
    spawn("ocr-load", &outputs, move || {
        reading::read_in(&languages, &reader, build_reader, reading::RETRY, &reader_outputs, &reader_events);
    })?;
    if let Some(file) = inputs.match_file {
        spawn("match", &outputs, move || keeper::save_all(&file, &matches))?;
    }
    let (tracker_shared, tracker_events) = (Arc::clone(&shared), events.clone());
    spawn("tracker", &outputs, move || tracker::track(&tracker_shared, overlay.as_ref(), &tracker_events))?;
    Ok(Runtime { events, shared, catalog })
}
