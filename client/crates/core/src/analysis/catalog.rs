//! The live-mapping catalog (~120 KB) of each mode, kept until the backend moves on. No
//! request on the hot path checks it: every ranking names its snapshot, and one naming another
//! drops the catalog (`forget`), as does the engine's `/health` check while something is shown.
//! Analyses that miss at once each download it, so a snapshot may be downloaded more than once.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
};

use crate::{
    api::{GameMode, LiveMapping},
    source::{Backend, SourceError},
};

#[derive(Debug, Default)]
pub struct Catalog {
    state: Mutex<State>,
}

#[derive(Debug, Default)]
struct State {
    /// Counts `forget`s: a download that began before one belongs to the old backend.
    generation: u64,
    /// Counts downloads begun: of two in flight, the one begun last may hold a newer snapshot.
    downloads: u64,
    by_mode: HashMap<GameMode, Cached>,
}

#[derive(Debug)]
struct Cached {
    download: u64,
    mapping: Arc<LiveMapping>,
}

impl State {
    fn forget(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.by_mode.clear();
    }
}

impl Catalog {
    /// The cached catalog, else a fresh download. The lock is never held across the request:
    /// two threads missing at once both download, and the one begun last is kept and used.
    pub fn current(&self, backend: &dyn Backend, mode: GameMode) -> Result<Arc<LiveMapping>, SourceError> {
        let (generation, download) = {
            let mut state = self.lock();
            if let Some(cached) = state.by_mode.get(&mode) {
                return Ok(Arc::clone(&cached.mapping));
            }
            state.downloads = state.downloads.wrapping_add(1);
            (state.generation, state.downloads)
        };
        let mapping = Arc::new(backend.mapping(mode)?);
        let mut state = self.lock();
        if state.generation != generation {
            return Ok(mapping);
        }
        match state.by_mode.get(&mode) {
            Some(newer) if newer.download > download => Ok(Arc::clone(&newer.mapping)),
            _ => {
                state.by_mode.insert(mode, Cached { download, mapping: Arc::clone(&mapping) });
                Ok(mapping)
            }
        }
    }

    pub fn cached(&self, mode: GameMode) -> Option<Arc<LiveMapping>> {
        self.lock().by_mode.get(&mode).map(|cached| Arc::clone(&cached.mapping))
    }

    /// The backend moved to another snapshot or another server.
    pub fn forget(&self) {
        self.lock().forget();
    }

    /// `forget`, unless `used` is no longer cached: a catalog downloaded since then is newer.
    /// One lock for both, so a catalog cached in between is never the one dropped.
    pub fn forget_if_cached(&self, used: &Arc<LiveMapping>) {
        let mut state = self.lock();
        if state.by_mode.values().any(|cached| Arc::ptr_eq(&cached.mapping, used)) {
            state.forget();
        }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        api::{AugmentsRequest, AugmentsResponse, Health, ItemsRequest, ItemsResponse, ResolveRequest, Resolved},
        testing::Recorded,
    };

    /// The recorded backend, with `during` run on every catalog while its download is in flight.
    struct Hooked<F> {
        recorded: Recorded,
        during: F,
    }

    impl<F: Fn(LiveMapping) -> LiveMapping + Send + Sync> Backend for Hooked<F> {
        fn arena(&self, request: &crate::arena::Request) -> Result<crate::arena::Decision, SourceError> {
            self.recorded.arena(request)
        }
        fn health(&self) -> Result<Health, SourceError> {
            self.recorded.health()
        }
        fn mapping(&self, mode: GameMode) -> Result<LiveMapping, SourceError> {
            self.recorded.mapping(mode).map(&self.during)
        }
        fn resolve_augment(&self, request: &ResolveRequest<'_>) -> Result<Resolved, SourceError> {
            self.recorded.resolve_augment(request)
        }
        fn augments(&self, request: &AugmentsRequest<'_>) -> Result<AugmentsResponse, SourceError> {
            self.recorded.augments(request)
        }
        fn items(&self, request: &ItemsRequest<'_>) -> Result<ItemsResponse, SourceError> {
            self.recorded.items(request)
        }
    }

    #[test]
    fn a_download_that_outlives_a_forget_is_used_once_and_not_kept() {
        let catalog = Catalog::default();
        let backend = Hooked {
            recorded: Recorded::default(),
            during: |mapping| {
                catalog.forget();
                mapping
            },
        };
        assert!(catalog.current(&backend, GameMode::AramMayhem).is_ok());
        assert!(catalog.cached(GameMode::AramMayhem).is_none(), "it may belong to the old backend");
    }

    #[test]
    fn a_download_overtaken_by_a_later_one_does_not_replace_it() {
        let catalog = Catalog::default();
        let (started, first_started) = std::sync::mpsc::channel();
        let (release, released) = std::sync::mpsc::channel::<()>();
        let (started, released) = (Mutex::new(started), Mutex::new(released));
        let downloads = std::sync::atomic::AtomicUsize::new(0);
        let backend = Hooked {
            recorded: Recorded::default(),
            during: |mut mapping: LiveMapping| {
                if downloads.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0 {
                    started.lock().expect("unpoisoned").send(()).expect("the test waits");
                    released.lock().expect("unpoisoned").recv().expect("released");
                    mapping.snapshot_id = "snap_older".into();
                } else {
                    mapping.snapshot_id = "snap_newer".into();
                }
                mapping
            },
        };
        let older = std::thread::scope(|scope| {
            let older = scope.spawn(|| catalog.current(&backend, GameMode::AramMayhem));
            first_started.recv().expect("the first download began");
            let newer = catalog.current(&backend, GameMode::AramMayhem).expect("downloaded");
            assert_eq!(newer.snapshot_id, "snap_newer");
            release.send(()).expect("the first download waits");
            older.join().expect("no panic").expect("downloaded")
        });
        let cached = catalog.cached(GameMode::AramMayhem).expect("cached");
        assert_eq!((cached.snapshot_id.as_str(), older.snapshot_id.as_str()), ("snap_newer", "snap_newer"));
    }

    #[test]
    fn a_late_eviction_spares_a_catalog_downloaded_since() {
        let catalog = Catalog::default();
        let backend = Hooked { recorded: Recorded::default(), during: |mapping| mapping };
        let used = catalog.current(&backend, GameMode::AramMayhem).expect("downloaded");
        catalog.forget();
        let newer = catalog.current(&backend, GameMode::AramMayhem).expect("downloaded");
        catalog.forget_if_cached(&used);
        assert!(catalog.cached(GameMode::AramMayhem).is_some_and(|cached| Arc::ptr_eq(&cached, &newer)));
    }
}
