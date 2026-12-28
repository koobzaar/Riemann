//! One analysis: from the engine's snapshot of the match and screen (`Work`) to everything the
//! overlay shows (`Analysis`), through the backend and the title reader. Runs on a worker
//! thread; `Current::check` stops it as soon as the engine has moved on.

mod arena;
mod cards;
mod catalog;
mod items;
mod offer;
mod rows;
mod sales;
mod scored;
mod shop;

use std::{
    collections::BTreeMap,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};

pub use arena::LastDecision;
pub use cards::CardTitle;
pub use catalog::Catalog;
pub use items::{BuildOption, Items, LastItems, MAX_ITEMS, Matchup, TearOffer};
pub use offer::{BackendFailure, Badge, Doubt, MAX_CHOSEN, OfferStatus, Offered, Pivot, Trio};
pub use rows::{ItemRow, TEAR_ID, TearState};
pub(crate) use rows::{grown_from, stacking};
pub use sales::Sale;
pub use scored::{Over, Scored};

use riemann_vision::{FrameColor, Title};

use crate::{
    api::{AugmentBindings, Context, ScoringMode},
    game::{Match, MatchError},
    i18n::Locale,
    rules::DisplayState,
    source::{Backend, SourceError, TitleReader},
};

/// What a card on screen shows, still to be read.
#[derive(Debug, Clone, PartialEq)]
pub struct Face {
    pub title: Arc<Title>,
    /// Arena.
    pub description: Option<Arc<Title>>,
    pub color: Option<FrameColor>,
}

impl Face {
    pub fn of(card: &riemann_vision::Card) -> Self {
        Self { title: Arc::clone(&card.title), description: card.description.clone(), color: card.color }
    }
}

/// A card of the offer on screen, with what is already known of its title.
#[derive(Debug, Clone, PartialEq)]
pub enum WorkCard {
    /// Resolved by an earlier analysis of the same card: `(id, name)`, not read again.
    Known(String, String),
    /// Found to be a stat shard by an earlier analysis, by the name read on it: not read again
    /// either.
    Shard(String),
    /// The same for an Arena card: its text, which the evaluator resolves.
    Read(crate::arena::Card),
    /// The title the player typed, used instead of the image.
    Corrected(String),
    Unread(Face),
    /// It may say something else than it did: read again, and what it was if that comes to
    /// nothing.
    Changed(Face, Box<WorkCard>),
    /// A text the backend refused for good: not asked again until it or the catalog changes.
    Refused(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct WorkOffer {
    pub cards: Vec<WorkCard>,
    /// The player gives up the card picked.
    pub removal: bool,
}

/// Everything an analysis depends on, copied out of the engine.
#[derive(Debug, Clone, PartialEq)]
pub struct Work {
    pub revision: u64,
    pub arena: Option<Box<crate::arena::Input>>,
    pub game: Match,
    pub offer: Option<WorkOffer>,
    /// The player's language, for every text the client writes.
    pub locale: Locale,
    /// The language of the titles on screen, for resolving what OCR read.
    pub reading: Locale,
    pub chosen: Vec<String>,
    pub binding: Option<AugmentBindings>,
    pub display: DisplayState,
    pub selected_core_build: Option<Vec<String>>,
}

#[derive(Debug, Clone)]
pub struct Analysis {
    pub revision: u64,
    pub arena: Option<Box<crate::arena::ResultData>>,
    pub catalog: Arc<crate::api::LiveMapping>,
    /// The language its texts were written in: the view writes the rest in the same one.
    pub locale: Locale,
    /// What the game calls the champions of the match, by id, when it speaks that language.
    pub champions: BTreeMap<String, String>,
    pub offered: Option<Offered>,
    pub items: Option<Items>,
    /// The augments the player held.
    pub chosen: Vec<String>,
}

/// How much an analysis says of an offered card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Standing {
    Unread,
    /// Scored without a place: another card is unread.
    Scored,
    Ranked,
}

impl Analysis {
    pub(crate) fn standing(&self, index: usize) -> Standing {
        let (scored, partial) = if let Some(result) = &self.arena {
            let decision = &result.decision;
            (decision.ranked.iter().any(|c| c.index == Some(index)), !decision.unreadable.is_empty())
        } else if let Some(offered) = &self.offered {
            (offered.badges.iter().any(|badge| badge.position == index), offered.partial)
        } else {
            (false, false)
        };
        match (scored, partial) {
            (false, _) => Standing::Unread,
            (true, true) => Standing::Scored,
            (true, false) => Standing::Ranked,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum AnalysisError {
    #[error(transparent)]
    Source(#[from] SourceError),
    /// With the catalog that lacks something of the match.
    #[error("{0}")]
    Match(MatchError, Arc<crate::api::LiveMapping>),
    #[error("the backend answered for another catalog snapshot")]
    SnapshotChanged,
    #[error("superseded by a newer state")]
    Stale,
    /// A bug: the state that led to it would lead to it again.
    #[error("the analysis panicked")]
    Panicked,
}

/// What an analysis runs against. Cheap to clone into the worker thread.
#[derive(Clone)]
pub struct Analyzer {
    pub backend: Arc<dyn Backend>,
    pub reader: Arc<dyn TitleReader>,
    pub catalog: Arc<Catalog>,
    pub last_items: Arc<LastItems>,
    pub last_decision: Arc<LastDecision>,
    /// The engine's revision; a different value means this work is stale.
    pub revision: Arc<AtomicU64>,
}

impl std::fmt::Debug for Analyzer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Analyzer").field("revision", &self.revision).finish_non_exhaustive()
    }
}

/// Whether the work is still the engine's latest.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Current<'a> {
    revision: &'a AtomicU64,
    wanted: u64,
}

impl Current<'_> {
    pub(crate) fn check(self) -> Result<(), AnalysisError> {
        if self.revision.load(Ordering::Acquire) == self.wanted { Ok(()) } else { Err(AnalysisError::Stale) }
    }
}

/// Starts `job` on a named thread of `scope`, which ends with it. An analysis starts a few
/// (one per card to read, the Build panel's pools) and the engine runs at most two analyses at
/// once. A system that refuses a thread fails the analysis, which is asked again, not the app.
fn spawn<'scope, T: Send + 'scope>(
    scope: &'scope std::thread::Scope<'scope, '_>,
    name: &str,
    job: impl FnOnce() -> T + Send + 'scope,
) -> Result<std::thread::ScopedJoinHandle<'scope, T>, AnalysisError> {
    std::thread::Builder::new()
        .name(format!("analysis {name}"))
        .spawn_scoped(scope, job)
        .map_err(|error| AnalysisError::Source(SourceError::Unavailable(format!("analysis thread: {error}"))))
}

/// A scoped job's result; a panic in it is a bug and continues as the caller's panic.
fn join<T>(job: std::thread::ScopedJoinHandle<'_, T>) -> T {
    job.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))
}

#[cfg(test)]
mod tests;

pub(crate) fn same_snapshot(expected: &str, got: &str) -> Result<(), AnalysisError> {
    if expected == got { Ok(()) } else { Err(AnalysisError::SnapshotChanged) }
}

impl Analyzer {
    pub fn run(&self, work: &Work) -> Result<Analysis, AnalysisError> {
        let mapping = self.catalog.current(self.backend.as_ref(), work.game.mode)?;
        let result = self.analyze(work, &mapping);
        if matches!(result, Err(AnalysisError::SnapshotChanged)) {
            self.catalog.forget_if_cached(&mapping);
        }
        result
    }

    fn synced_since(&self, mapping: &crate::api::LiveMapping) -> bool {
        let health = self.backend.health().ok().and_then(|h| h.snapshot_id);
        health.is_some_and(|snapshot| !snapshot.is_empty() && snapshot != mapping.snapshot_id)
    }

    fn analyze(&self, work: &Work, mapping: &Arc<crate::api::LiveMapping>) -> Result<Analysis, AnalysisError> {
        let current = Current { revision: &self.revision, wanted: work.revision };
        current.check()?;
        if let Some(state) = work.game.arena.as_deref() {
            return self.arena(work, state, mapping, current);
        }
        let context = match request_context(work, mapping) {
            // The backend may have synced the patch since this catalog was downloaded: a changed
            // snapshot, so the engine resolves the cards again and the next try downloads the
            // new catalog. Nothing else asks the backend while this fails.
            Err(MatchError::CatalogMissing) if self.synced_since(mapping) => {
                return Err(AnalysisError::SnapshotChanged);
            }
            context => context.map_err(|error| AnalysisError::Match(error, Arc::clone(mapping)))?,
        };
        let rows = rows::RowMaker::new(mapping, work.locale);
        let backend = self.backend.as_ref();
        let reader = self.reader.as_ref();
        let wants_items = work.display != DisplayState::Hidden;
        let item_context = wants_items.then(|| shop::item_context(work, &context, mapping));
        // The items named beside each card answer the enemies, as the shop will. Gold is not part of them.
        let offer_context = Context { current_gold: None, ..shop::item_context(work, &context, mapping) };
        let rank_offer = || {
            work.offer
                .as_ref()
                .map(|offer| offer::augments(offer, work, &offer_context, &rows, backend, reader, current))
        };
        let build_panel = || {
            item_context
                .as_ref()
                .map(|item_context| self.last_items.sections(work, item_context, mapping, &rows, backend, current))
        };
        // Ranking the cards and the Build panel are independent requests: in parallel, the
        // slower of the two sets the latency instead of their sum.
        let (offered, items) = if work.offer.is_some() && wants_items {
            std::thread::scope(|scope| {
                let offered = spawn(scope, "offer", rank_offer);
                let items = build_panel();
                (offered.map_or_else(|error| Some(Err(error)), join), items)
            })
        } else {
            (rank_offer(), build_panel())
        };
        let offered = offered.transpose()?;
        let items = items.transpose()?;
        current.check()?;
        Ok(Analysis {
            revision: work.revision,
            arena: None,
            catalog: Arc::clone(mapping),
            locale: work.locale,
            champions: champions(work, mapping),
            offered,
            items,
            chosen: work.chosen.clone(),
        })
    }
}

fn champions(work: &Work, mapping: &crate::api::LiveMapping) -> BTreeMap<String, String> {
    let names = work.game.called.iter().filter(|_| work.reading == work.locale);
    names.map(|(alias, name)| (mapping.champions.get(alias).unwrap_or(alias).clone(), name.clone())).collect()
}

/// The request fields every recommendation shares.
fn request_context(work: &Work, mapping: &crate::api::LiveMapping) -> Result<Context, MatchError> {
    let (champion_id, current_items) = work.game.scoring_context(mapping)?;
    // Without a binding the player set, the backend infers it from the inventory.
    let augment_bindings = work
        .chosen
        .iter()
        .any(|a| a == "weapon_of_destiny")
        .then(|| work.binding.clone().unwrap_or(AugmentBindings::Auto));
    Ok(Context {
        scoring_mode: ScoringMode::Winrate,
        mode: work.game.mode,
        champion_id,
        chosen_augments: work.chosen.clone(),
        current_items,
        locale: mapping.language(work.locale).to_owned(),
        observed_crit_chance: work.game.crit,
        augment_bindings,
        enemies: None,
        allies: None,
        player_stats: None,
        current_gold: None,
    })
}
