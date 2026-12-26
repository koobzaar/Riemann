//! Live Client readings: a match starts, changes and ends.

use serde_json::Value;

use super::{CLOCK_REWIND_S, DISCONNECT_GRACE_S, Engine, FirstLegendary, Outage, Status, locked};
use crate::{
    api::GameMode,
    game::{Match, MatchError, parse_match, parse_moment},
    rules::{AnalysisInputs, DisplayState, auto_open, display_state},
    source::SourceError,
};

const WEAPON_OF_DESTINY: &str = "weapon_of_destiny";

impl Engine {
    pub(super) fn on_game(&mut self, read: Result<Value, SourceError>, now: f64) {
        // An outage may have outlasted the grace since the last tick.
        if read.is_ok() && self.outage.take_if(|outage| now - outage.since >= DISCONNECT_GRACE_S).is_some() {
            self.apply_match(None, now);
        }
        self.port_taken = matches!(read, Err(SourceError::Invalid(_)));
        let parsed = match read {
            Ok(mut data) => {
                self.recognize(&mut data, now);
                parse_match(&data, self.crit_unit).map_err(Some)
            }
            Err(_) => Err(None),
        };
        match parsed {
            Ok(game) => {
                self.outage = None;
                self.apply_match(Some(game), now);
            }
            Err(Some(MatchError::Ended)) => {
                self.status = Status::Match(MatchError::Ended);
                self.outage = None;
                self.apply_match(None, now);
            }
            Err(error) => {
                // A short outage keeps the match and what is shown (the grace ends in `step`).
                let since = self.outage.as_ref().map_or(now, |outage| outage.since);
                self.outage = Some(Outage { since, status: error.map_or(Status::LiveUnavailable, Status::Match) });
            }
        }
    }

    /// Puts back who each player is in a reading of a match.
    fn recognize(&mut self, data: &mut Value, now: f64) {
        let Ok((mode, clock)) = parse_moment(data) else { return };
        // The next match can have the same players, with other champions.
        if self.session.game.as_ref().is_some_and(|last| mode != last.mode || clock < last.clock - CLOCK_REWIND_S) {
            self.reset();
        }
        let played = self.kept.as_ref().and_then(|kept| kept.champion_of(mode, now - clock));
        self.session.roster.restore(data, clock, self.catalog.as_deref(), played);
    }

    pub(super) fn apply_match(&mut self, game: Option<Match>, now: f64) {
        let Some(mut game) = game else {
            if self.session.game.is_some() {
                self.reset();
            }
            return;
        };
        let previous = self.session.game.take();
        self.session.began = now - game.clock;
        if previous.is_none() {
            self.resume(&mut game);
        }
        if let Some(current) = game.arena.as_deref_mut() {
            self.session.arena.observe(current, previous.as_ref().and_then(|p| p.arena.as_deref()), game.clock);
            let changed = previous.as_ref().is_none_or(|prev| prev.arena != game.arena);
            self.session.game = Some(game);
            self.refresh_display(true);
            if changed {
                self.invalidate(previous.is_none());
            }
            return;
        }
        self.see_legendaries(&game);
        let bound = self.bind_first_legendary_in(&game);
        let session = &mut self.session;
        if previous.as_ref().is_some_and(|p| p.is_dead) && !game.is_dead {
            session.respawned_at = Some(game.clock);
        }
        let catalog = self.catalog.as_deref();
        let changed =
            previous.as_ref().is_none_or(|p| AnalysisInputs::of(p, catalog) != AnalysisInputs::of(&game, catalog));
        session.game = Some(game);
        self.refresh_display(true);
        if bound || changed {
            self.invalidate(previous.is_none());
        }
    }

    /// Mayhem's first Legendary: Weapon of Destiny binds to it.
    fn see_legendaries(&mut self, game: &Match) {
        if game.mode != GameMode::AramMayhem || self.session.picks.first_legendary != FirstLegendary::Unseen {
            return;
        }
        // An item the catalog lacks could be the first one.
        let Some(catalog) = self.catalog.as_ref().filter(|catalog| game.scoring_context(catalog).is_ok()) else {
            return;
        };
        let mut legendaries = game.legendaries(catalog);
        self.session.picks.first_legendary = match legendaries.len() {
            0 => return,
            1 => FirstLegendary::Known(legendaries.swap_remove(0)),
            _ => FirstLegendary::Unknown,
        };
    }

    /// Sees the current match's Legendaries again and binds Weapon of Destiny to the first.
    pub(super) fn learn_first_legendary(&mut self) -> bool {
        match self.session.game.take() {
            Some(game) => {
                self.see_legendaries(&game);
                let bound = self.bind_first_legendary_in(&game);
                self.session.game = Some(game);
                bound
            }
            None => false,
        }
    }

    pub(super) fn bind_first_legendary(&mut self) -> bool {
        match self.session.game.take() {
            Some(game) => {
                let bound = self.bind_first_legendary_in(&game);
                self.session.game = Some(game);
                bound
            }
            None => false,
        }
    }

    fn bind_first_legendary_in(&mut self, game: &Match) -> bool {
        let session = &mut self.session;
        let FirstLegendary::Known(first) = &session.picks.first_legendary else {
            return false;
        };
        if game.mode != GameMode::AramMayhem
            || session.picks.binding.is_some()
            || !session.picks.chosen.iter().any(|a| a == WEAPON_OF_DESTINY)
        {
            return false;
        }
        session.picks.binding = Some(locked(first.clone()));
        true
    }

    /// The item view for the current screen; `hide` drops what is shown when it turns hidden.
    pub(super) fn refresh_display(&mut self, hide: bool) {
        let session = &mut self.session;
        let Some(game) = &session.game else { return };
        // Arena phase changes arrive from the HUD as well as the Live Client. A manual
        // toggle holds until the next transition, even when new recommendations arrive.
        let open = auto_open(game, session.respawned_at);
        if session.auto_open != Some(open) {
            session.auto_open = Some(open);
            session.minimized = !open;
        }
        let state = if self.overlay { display_state(game, !session.picks.opening_done) } else { DisplayState::Hidden };
        let before = session.display;
        if state == before {
            return;
        }
        session.display = state;
        // The Build panel's content is the same minimized or open: only showing it or not
        // asks for a new analysis.
        if !matches!(
            (before, state),
            (DisplayState::Shop, DisplayState::Chip) | (DisplayState::Chip, DisplayState::Shop)
        ) {
            self.invalidate(hide && state == DisplayState::Hidden);
        }
    }
}
