//! A source that is replaced while the app runs: the title reader follows the game's language.
//! Each call clones the current one out of the lock, so a replacement never waits for a
//! request in flight and a request never sees half a replacement.

use std::sync::{Arc, PoisonError, RwLock};

use riemann_core::source::{SourceError, TitleReader};
use riemann_vision::Gray;

pub struct Swap<T: ?Sized> {
    current: RwLock<Arc<T>>,
}

impl<T: ?Sized> std::fmt::Debug for Swap<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Swap").finish_non_exhaustive()
    }
}

impl<T: ?Sized> Swap<T> {
    pub fn new(current: Arc<T>) -> Self {
        Self { current: RwLock::new(current) }
    }

    pub fn get(&self) -> Arc<T> {
        Arc::clone(&self.current.read().unwrap_or_else(PoisonError::into_inner))
    }

    pub fn set(&self, next: Arc<T>) {
        *self.current.write().unwrap_or_else(PoisonError::into_inner) = next;
    }
}

impl TitleReader for Swap<dyn TitleReader> {
    fn read(&self, title: &Gray) -> Result<String, SourceError> {
        self.get().read(title)
    }
}

/// Reads nothing: the app runs without OCR until a language with a Windows pack is chosen,
/// and the controls window says why.
#[derive(Debug)]
pub struct NoReader(pub String);

impl TitleReader for NoReader {
    fn read(&self, _: &Gray) -> Result<String, SourceError> {
        Err(SourceError::Unavailable(self.0.clone()))
    }
}
