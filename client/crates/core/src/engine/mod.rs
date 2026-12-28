//! The overlay's state machine. A pure reducer: the app feeds it what the threads observed
//! (`Event`) with the time, and executes what it returns (`Effect`). It never blocks, never
//! does IO, and owns every rule about when to analyze and what to show.

mod arena;
mod command;
mod event;
mod game;
mod kept;
mod output;
mod pick;
mod screen;
mod shown;
#[cfg(test)]
mod tests;

use std::{collections::HashMap, sync::Arc};

use riemann_vision::{Blocked, Offer, Size};
use serde::{Deserialize, Serialize};

pub use self::{
    event::{Capture, Command, Effect, Event, Window},
    kept::Kept,
    output::{Asked, AskedCard, CaptureOrder, CaptureRate, Chosen, Controls, Message, Status},
};
use self::{
    kept::Picks,
    pick::Press,
    shown::{Closed, Course, Shown},
};
use crate::{
    analysis::{Analysis, BackendFailure, Items, MAX_CHOSEN, Work, WorkOffer},
    api::{AugmentBindings, Health, LiveMapping, Unnamed},
    game::{CritUnit, Match},
    i18n::Locale,
    roster::Roster,
    rules::DisplayState,
};

/// A match survives a Live Client outage this long.
const DISCONNECT_GRACE_S: f64 = 10.0;
/// An analysis that failed is tried again after this.
const RETRY_S: f64 = 1.0;
/// While the backend stays silent the waits grow up to this: asking it more often would not
/// help one that is overloaded.
const MAX_RETRY_S: f64 = 5.0;
/// The same, when the backend answered with something that would most likely come again.
const BROKEN_RETRY_S: f64 = 15.0;
/// The player is told once the backend has failed to answer for this long.
const OFFLINE_AFTER_S: f64 = 3.0;
/// The same, while an answer may still come.
const SLOW_AFTER_S: f64 = 5.0;
/// A card whose title did not resolve is read again from a newer frame after this: the first
/// reading often catches it moving. Each time it fails the wait doubles, up to `MAX_DOUBLINGS`:
/// a title the catalog lacks stays unknown.
const UNREADABLE_RETRY_S: f64 = 0.25;
const MAX_DOUBLINGS: u32 = 4;
/// A panel that turns incomplete (a tooltip over a title) keeps its badges this long.
const INCOMPLETE_GRACE_S: f64 = 2.0;
/// A failed grab keeps what is shown while the last good frame is this recent.
const SAMPLE_MAX_AGE_S: f64 = 0.75;
/// While something is shown, the backend is asked this often whether its catalog changed. Every
/// analysis notices it too. Before a match it is asked until it answers once.
const HEALTH_EVERY_S: f64 = 30.0;
/// The strip tells of a build that changed by itself for this long.
const NEWS_S: f64 = 15.0;
/// Readings in a row that fail before the player is told a card cannot be read: by then it has
/// long stopped moving.
const GIVE_UP_AFTER: u32 = 4;
/// A new reading this far behind the last one is a new match.
const CLOCK_REWIND_S: f64 = 5.0;
/// A new state starts its analysis while a stale one still waits on the network, instead of
/// queueing behind it; the stale one stops at its next check.
const MAX_IN_FLIGHT: usize = 2;

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum FirstLegendary {
    #[default]
    Unseen,
    Known(String),
    /// First seen together with others: the purchase order is unknown.
    Unknown,
}

#[derive(Debug, Default)]
struct Screen {
    client: Option<Size>,
    offer: Option<Offer>,
    /// The Arena scoreboard is open over the cards.
    board: bool,
    blocked: Option<Blocked>,
    incomplete_since: Option<f64>,
    seen_at: Option<f64>,
    /// Card titles by fingerprint: resolved ones are not read again.
    titles: HashMap<u64, (String, String)>,
    /// The cards that are a stat shard, and the name read on each: not read again, and nothing
    /// to name or to pick an augment from.
    shards: HashMap<u64, String>,
    /// What was read on each Arena card the evaluator understood: not read again either.
    readings: HashMap<u64, crate::arena::Card>,
    corrections: HashMap<u64, String>,
    /// What was last read or typed on a card left without a title, for the player to correct.
    read: HashMap<u64, String>,
    /// Texts the backend refused for good, by card: asked again only once they or the catalog
    /// change.
    refused: HashMap<u64, String>,
    unreadable: Vec<u64>,
    /// Cards whose text may have changed under the same title, to be read again.
    reread: Vec<u64>,
}

#[derive(Debug, Default)]
struct Session {
    arena: crate::arena::Tracker,
    roster: Roster,
    game: Option<Match>,
    /// When the game's clock read zero.
    began: f64,
    picks: Picks,
    press: Option<Press>,
    /// The Build panel as it was when a build on offer was picked.
    picker: Option<Box<Items>>,
    respawned_at: Option<f64>,
    auto_open: Option<bool>,
    minimized: bool,
    display: DisplayState,
    screen: Screen,
    /// What the player last typed for an augment, when it named none.
    refused: Option<(String, Unnamed)>,
    submitted: Option<u64>,
    retry_at: Option<f64>,
    /// Readings in a row that left a card of this offer without a title.
    failures: u32,
    shown: Option<Shown>,
    closed: Option<Closed>,
    course: Option<Course>,
}

/// The game does not answer, or answers with something that is no match.
#[derive(Debug)]
struct Outage {
    since: f64,
    status: Status,
}

#[derive(Debug)]
pub struct Engine {
    locale: Locale,
    crit_unit: Option<CritUnit>,
    overlay: bool,
    window: Option<Window>,
    outage: Option<Outage>,
    /// Something that is not the game answers where the game would.
    port_taken: bool,
    kept: Option<Kept>,
    /// Whether the backend answers, as far as is known outside a match.
    reached: Option<bool>,
    /// When the first analysis that the backend failed to answer was asked for.
    silent_since: Option<f64>,
    /// When the backend last answered in this match.
    answered_at: Option<f64>,
    catalog: Option<Arc<LiveMapping>>,
    /// The snapshot a health check answered after the catalog was dropped: its download is on
    /// the way, so the same answer does not drop it again.
    awaited: Option<String>,
    revision: u64,
    /// The work handed out: its revision, and when.
    in_flight: Vec<(u64, f64)>,
    forget_catalog: bool,
    health: (bool, f64),
    /// The game patch of the backend's data, as it last said.
    patch: Option<String>,
    status: Status,
    session: Session,
    /// Counts changes to `session.shown`, across matches: part of the view's key.
    shown_changes: u64,
    /// Counts the matches: a grab ordered in an earlier one is not read.
    matches: u64,
    sent: output::Sent,
}

impl Engine {
    /// `crit_unit`: how the game source reports crit chance (`None`: unknown, not sent).
    /// `overlay`: the player's saved switch, in force before the first event.
    pub fn new(locale: Locale, crit_unit: Option<CritUnit>, overlay: bool) -> Self {
        Self {
            locale,
            crit_unit,
            overlay,
            window: None,
            outage: None,
            port_taken: false,
            kept: None,
            reached: None,
            silent_since: None,
            answered_at: None,
            catalog: None,
            awaited: None,
            revision: 0,
            in_flight: Vec::with_capacity(MAX_IN_FLIGHT),
            forget_catalog: false,
            health: (false, f64::NEG_INFINITY),
            patch: None,
            status: Status::WaitingMatch,
            session: Session::default(),
            shown_changes: 0,
            matches: 0,
            sent: output::Sent::default(),
        }
    }

    /// The analysis worker compares this with the work it runs and stops when it moved on.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn handle(&mut self, event: Event, now: f64) -> Vec<Effect> {
        match event {
            Event::Press(point) => self.on_press(point, now),
            Event::Point(point) => self.on_point(point, now),
            Event::Window(window) => self.on_window(window),
            Event::Game(read) => self.on_game(read, now),
            Event::Capture(game, capture) => self.on_capture(game, capture, now),
            Event::Analyzed(revision, result) => self.on_analyzed(revision, result, now),
            Event::Health(health) => self.on_health(health),
            Event::Command(command) => self.on_command(command),
            Event::ReaderReady => self.on_reader_ready(),
            Event::Tick => {}
        }
        let mut effects = Vec::new();
        self.step(now, &mut effects);
        self.keep(&mut effects);
        self.sent.diff(self.outputs(now), &mut effects);
        effects
    }

    /// The language of the titles on screen.
    fn reading(&self) -> Locale {
        self.window.and_then(|w| w.language).unwrap_or(self.locale)
    }

    fn focused(&self) -> bool {
        self.window.is_some_and(|w| w.focused) && self.overlay
    }

    /// A new state: running work is stale. `hide` also drops what is shown.
    fn invalidate(&mut self, hide: bool) {
        self.revision += 1;
        if hide {
            self.show(None);
        }
    }

    fn show(&mut self, analysis: Option<Box<Analysis>>) {
        let cards = self.session.screen.fingerprints();
        self.session.shown = analysis.map(|analysis| Shown::new(analysis, cards));
        self.shown_changes += 1;
    }

    /// The backend's catalog changed: the next analysis downloads it, and the titles resolved
    /// with the old one are resolved again (an id may have moved).
    fn drop_catalog(&mut self) {
        self.catalog = None;
        self.forget_catalog = true;
        self.session.screen.forget_titles();
        self.invalidate(false);
    }

    /// A new match: the first analysis brings its catalog, from the analyzer's cache when one
    /// was downloaded before.
    fn reset(&mut self) {
        self.session = Session::default();
        self.matches += 1;
        self.catalog = None;
        self.awaited = None;
        self.patch = None;
        self.shown_changes += 1;
        if self.silent_since.take().is_some() {
            self.reached = None;
        }
        self.answered_at = None;
        self.invalidate(true);
    }

    fn on_window(&mut self, window: Option<Window>) {
        let reading = self.reading();
        if window.map(|w| w.id) != self.window.map(|w| w.id) {
            self.reset();
            self.status = Status::WaitingMatch;
        }
        self.window = window;
        if self.reading() != reading {
            self.invalidate(false);
        }
    }

    /// Titles that failed while the reader loaded, or with the last language's, read again now.
    fn on_reader_ready(&mut self) {
        if !self.session.screen.unreadable.is_empty() {
            self.invalidate(false);
        }
    }

    /// A backend that answers with another snapshot than the catalog in use re-synced.
    /// What is shown keeps its catalog until the new one arrives: the comparison is with the
    /// catalog in use, else the one on its way.
    fn on_health(&mut self, health: Option<Health>) {
        self.health.0 = false;
        self.reached = Some(health.is_some());
        if self.session.game.as_ref().is_some_and(|g| g.arena.is_some()) {
            return;
        }
        let Some(health) = health else { return };
        self.patch = health.catalog_patch;
        let Some(answered) = health.snapshot_id.filter(|s| !s.is_empty()) else { return };
        let in_use = self.catalog.as_ref().map(|c| c.snapshot_id.as_str()).or(self.awaited.as_deref());
        match in_use {
            Some(in_use) if in_use != answered => self.drop_catalog(),
            Some(_) => return,
            // None yet, or dropped already (a snapshot that changed mid-analysis): the next
            // analysis brings it.
            None => {}
        }
        self.awaited = Some(answered);
    }

    fn on_analyzed(&mut self, revision: u64, result: Result<Box<Analysis>, crate::analysis::AnalysisError>, now: f64) {
        use crate::analysis::AnalysisError as E;
        let asked = self.in_flight.iter().position(|(running, _)| *running == revision);
        let asked_at = asked.map_or(now, |index| self.in_flight.remove(index).1);
        if revision != self.revision || !self.focused() || self.session.screen.client.is_none() {
            return;
        }
        // Capture stalled: the screen may have changed since this analysis started.
        if self.session.screen.seen_at.is_none_or(|at| now - at > SAMPLE_MAX_AGE_S) {
            self.session.retry_at = Some(now + RETRY_S);
            return;
        }
        let analysis = match result {
            Ok(analysis) => analysis,
            Err(E::Stale) => return,
            Err(E::Match(error, catalog)) => {
                // With it the roster learns the champion once the form it was first seen in ends.
                self.catalog = Some(catalog);
                self.awaited = None;
                return self.failed(Status::Match(error), now);
            }
            Err(E::Panicked) => {
                self.status = Status::BackendUnavailable;
                self.session.retry_at = Some(now + BROKEN_RETRY_S);
                return;
            }
            Err(E::SnapshotChanged) => {
                self.catalog = None;
                self.session.screen.forget_titles();
                return self.failed(Status::BackendUnavailable, now);
            }
            Err(E::Source(error)) => {
                self.status = Status::BackendUnavailable;
                let silent = now - *self.silent_since.get_or_insert(asked_at);
                self.session.retry_at = Some(
                    now + match BackendFailure::of(&error) {
                        BackendFailure::Retry => silent.clamp(RETRY_S, MAX_RETRY_S),
                        BackendFailure::Broken => BROKEN_RETRY_S,
                    },
                );
                return;
            }
        };
        let silent_since = self.silent_since.take();
        self.reached = Some(true);
        let first_catalog = self.catalog.is_none();
        self.catalog = Some(Arc::clone(&analysis.catalog));
        self.awaited = None;
        if let Some(result) = &analysis.arena {
            self.answered_at = Some(now);
            self.arena_result(result, now);
            self.replace_shown(analysis, now);
            return;
        }
        // The match's first reading came before any catalog: its Legendaries are known now.
        if first_catalog && self.learn_first_legendary() {
            self.invalidate(false);
        }
        self.screen_learns(&analysis, now);
        if self.session.unpick_offered() {
            self.invalidate(false);
        }
        self.items_learn(&analysis);
        self.status = match &analysis.offered {
            Some(offered) if offered.backend.is_some() => {
                if offered.backend == Some(BackendFailure::Retry) {
                    self.silent_since = silent_since.or(Some(asked_at));
                    let due = now + RETRY_S;
                    self.session.retry_at = Some(self.session.retry_at.map_or(due, |at| at.min(due)));
                }
                Status::BackendUnavailable
            }
            Some(offered) => Status::Offer(offered.status),
            None => Status::Recommendations,
        };
        if self.silent_since.is_none() {
            self.answered_at = Some(now);
        }
        if analysis.offered.is_some() || analysis.items.is_some() {
            self.replace_shown(analysis, now);
        }
    }

    /// Cards were left without a title: they are read again.
    fn retry_unreadable(&mut self, now: f64) {
        let session = &mut self.session;
        let due = now + UNREADABLE_RETRY_S * f64::from(1u32 << session.failures.min(MAX_DOUBLINGS));
        session.failures += 1;
        session.retry_at = Some(session.retry_at.map_or(due, |at| at.min(due)));
    }

    /// The backend answered, but what it said cannot be used yet.
    fn failed(&mut self, status: Status, now: f64) {
        self.silent_since = None;
        self.status = status;
        self.session.retry_at = Some(now + RETRY_S);
    }

    /// Close Mayhem's opening picker after a purchase or an unpinned shop ranking, and what the
    /// player wanted next once they bought something.
    fn items_learn(&mut self, analysis: &Analysis) {
        let Some(items) = &analysis.items else { return };
        let session = &mut self.session;
        let mayhem = session.game.as_ref().is_some_and(|g| g.mode == crate::api::GameMode::AramMayhem);
        if !session.picks.opening_done
            && mayhem
            && items.display == DisplayState::Shop
            && items.builds.is_empty()
            && (items.selected_build.is_none() || items.path.iter().any(|item| item.owned))
        {
            session.picks.opening_done = true;
            self.refresh_display(false);
        }
        let session = &mut self.session;
        if items.selected_build.is_none() {
            session.picks.selected_core_build = None;
        }
        let before = session.shown.as_ref().and_then(|shown| shown.analysis.items.as_ref());
        let bought = before.is_some_and(|before| !before.owned().eq(items.owned()));
        session.picks.wanted.take_if(|wanted| bought || items.owns(wanted) || items.complete);
    }

    fn step(&mut self, now: f64, effects: &mut Vec<Effect>) {
        if self.outage.as_ref().is_some_and(|outage| now - outage.since >= DISCONNECT_GRACE_S) {
            self.apply_match(None, now);
        }
        if !self.focused() || self.session.game.is_none() {
            self.clear_screen();
        }
        let (pending, last) = self.health;
        let session = &self.session;
        let mayhem_shown =
            session.screen.client.is_some() && session.shown.as_ref().is_some_and(|s| s.analysis.arena.is_none());
        let unheard = session.game.is_none() && self.reached != Some(true);
        if (mayhem_shown || unheard) && !pending && now - last >= HEALTH_EVERY_S {
            self.health = (true, now);
            effects.push(Effect::CheckHealth);
        }
        if std::mem::take(&mut self.forget_catalog) {
            effects.push(Effect::ForgetCatalog);
        }
        if self.session.arena.standings_due(self.analyzing()) {
            self.invalidate(false);
        }
        if let Some(work) = self.due_work(now) {
            self.session.screen.reread.clear();
            self.in_flight.push((self.revision, now));
            self.session.submitted = Some(self.revision);
            self.session.retry_at = None;
            effects.push(Effect::Analyze(Box::new(work)));
        }
    }

    /// The current state is being analyzed.
    fn analyzing(&self) -> bool {
        self.in_flight.iter().any(|(running, _)| *running == self.revision)
    }

    fn due_work(&self, now: f64) -> Option<Work> {
        let session = &self.session;
        let game = session.game.as_ref()?;
        session.screen.client?;
        let wanted =
            (session.screen.offer.is_some() && game.arena.is_none()) || session.display != DisplayState::Hidden;
        let due = session.submitted != Some(self.revision) || session.retry_at.is_some_and(|at| now >= at);
        let busy = self.analyzing() || self.in_flight.len() >= MAX_IN_FLIGHT;
        if busy || !self.focused() || !wanted || !due {
            return None;
        }
        let screen = &session.screen;
        let offer = screen.offer.as_ref().map(|offer| WorkOffer {
            cards: offer.cards.iter().map(|card| screen.work(card)).collect(),
            removal: offer.removal(),
        });
        Some(Work {
            revision: self.revision,
            arena: game.arena.as_ref().map(|_| session.arena.input()),
            game: game.clone(),
            offer,
            locale: self.locale,
            reading: self.reading(),
            chosen: session.picks.chosen.clone(),
            binding: session.picks.binding.clone(),
            display: session.display,
            selected_core_build: session.picks.selected_core_build.clone(),
        })
    }
}

fn locked(item: String) -> AugmentBindings {
    AugmentBindings::Locked { weapon_of_destiny_item_id: item }
}
