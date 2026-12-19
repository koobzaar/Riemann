//! The client's inputs, one small sync trait each. Implementations live in `riemann-sources`
//! and are chosen by its registry; nothing else names a concrete source.
//!
//! Every call blocks the calling thread: the app runs each source on its own thread (game
//! poller, capture, analysis worker), never on the engine thread.

use riemann_vision::{Gray, Layout, Rect};

use crate::api::{
    AugmentsRequest, AugmentsResponse, GameMode, Health, ItemsRequest, ItemsResponse, LiveMapping, ResolveRequest,
    Resolved,
};

#[derive(Debug, thiserror::Error)]
pub enum SourceError {
    /// Not there right now: no match running, backend down, monitor gone. Retried by the
    /// caller's next cycle; never shown as a fault.
    #[error("unavailable: {0}")]
    Unavailable(String),
    #[error("timed out")]
    Timeout,
    #[error("HTTP status {0}")]
    Status(u16),
    /// The source answered with data that breaks its contract.
    #[error("invalid data: {0}")]
    Invalid(String),
}

/// The running match, as the Live Client Data API reports it.
pub trait GameSource: Send {
    fn read(&mut self) -> Result<serde_json::Value, SourceError>;

    /// How the documents report crit chance; `None` when unknown (no crit is sent).
    fn crit_unit(&self) -> Option<crate::game::CritUnit> {
        None
    }
}

/// A captured screen region. The caller keeps one across grabs so a source that can write in
/// place reuses `data`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pixels {
    pub width: usize,
    pub height: usize,
    pub layout: Layout,
    pub data: Vec<u8>,
}

impl Default for Pixels {
    fn default() -> Self {
        Self { width: 0, height: 0, layout: Layout::Rgba, data: Vec::new() }
    }
}

pub trait FrameSource: Send {
    /// Copies `area` (physical px, virtual-desktop coordinates) into `into`. On success `into`
    /// holds exactly `area`'s size.
    fn grab(&mut self, area: Rect, into: &mut Pixels) -> Result<(), SourceError>;
}

/// Card title text from a prepared title image (`riemann_vision::ocr_input`). A reader is
/// built for one language; changing the language builds a new one.
pub trait TitleReader: Send + Sync {
    fn read(&self, title: &Gray) -> Result<String, SourceError>;
}

pub trait Backend: Send + Sync {
    fn arena(&self, request: &crate::arena::Request) -> Result<crate::arena::Decision, SourceError>;
    fn health(&self) -> Result<Health, SourceError>;
    fn mapping(&self, mode: GameMode) -> Result<LiveMapping, SourceError>;
    fn resolve_augment(&self, request: &ResolveRequest<'_>) -> Result<Resolved, SourceError>;
    fn items(&self, request: &ItemsRequest<'_>) -> Result<ItemsResponse, SourceError>;
    fn augments(&self, request: &AugmentsRequest<'_>) -> Result<AugmentsResponse, SourceError>;
}
