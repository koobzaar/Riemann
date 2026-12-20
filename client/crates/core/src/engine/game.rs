//! Live Client readings: a match starts, changes and ends.

use serde_json::Value;

use super::{CLOCK_REWIND_S, DISCONNECT_GRACE_S, Engine, FirstLegendary, Status, locked};
use crate::{
    api::GameMode,
    game::{Match, MatchError, parse_match},
    rules::{AnalysisInputs, DisplayState, auto_open, display_state},
    source::SourceError,
};

/// Neeko disguises as other champions; her alias holds through them.
const NEEKO: &str = "neeko";
const WEAPON_OF_DESTINY: &str = "weapon_of_destiny";

impl Engine {
    pub(super) fn on_game(&mut self, read: Result<Value, SourceError>, now: f64) {
        // An outage that outlasted the grace since the last tick ends the match before the
        // reading is parsed, so the old match's confirmation of ARAM cannot carry over.
        if read.is_ok() && self.disconnected_at.is_some_and(|at| now - at >= DISCONNECT_GRACE_S) {
            self.disconnected_at = None;
            self.apply_match(None);
        }
        let parsed = match read {
            Ok(data) => parse_match(&data, self.confirm_mayhem, self.crit_unit).map_err(Some),
            Err(_) => Err(None),
        };
        match parsed {
            Ok(game) => {
                self.disconnected_at = None;
                self.apply_match(Some(game));
            }
            Err(Some(MatchError::Ended)) => {
                self.status = Status::Match(MatchError::Ended);
                self.apply_match(None);
            }
            Err(error) => {
                // A short outage keeps the match (the grace ends in `step`).
                self.disconnected_at.get_or_insert(now);
                self.status = error.map_or(Status::LiveUnavailable, Status::Match);
            }
        }
    }

    pub(super) fn apply_match(&mut self, game: Option<Match>) {
        let Some(mut game) = game else {
            if self.session.game.is_some() {
                self.reset();
            }
            return;
        };
        if self.session.game.as_ref().is_some_and(|p| game.mode != p.mode || game.clock < p.clock - CLOCK_REWIND_S) {
            self.reset();
        }
        let previous = self.session.game.take();
        if let Some(current) = game.arena.as_deref_mut() {
            self.session.arena.observe(current, previous.as_ref().and_then(|p| p.arena.as_deref()), game.clock);
            let changed = previous.as_ref().is_none_or(|prev| prev.arena != game.arena);
            let hide = previous.as_ref().is_none_or(|prev| {
                prev.items != game.items || prev.arena.as_ref().map(|a| a.phase) != game.arena.as_ref().map(|a| a.phase)
            });
            self.session.game = Some(game);
            self.refresh_display(true);
            if changed {
                self.invalidate(hide);
            }
            return;
        }
        if let Some(previous) = previous.as_ref().filter(|p| p.alias == NEEKO) {
            game.alias.clone_from(&previous.alias);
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
        if game.mode != GameMode::AramMayhem || self.session.first_legendary != FirstLegendary::Unseen {
            return;
        }
        let Some(catalog) = &self.catalog else { return };
        let mut legendaries = game.legendaries(catalog);
        self.session.first_legendary = match legendaries.len() {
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
        let FirstLegendary::Known(first) = &session.first_legendary else {
            return false;
        };
        if game.mode != GameMode::AramMayhem
            || session.binding.is_some()
            || !session.chosen.iter().any(|a| a == WEAPON_OF_DESTINY)
        {
            return false;
        }
        session.binding = Some(locked(first.clone()));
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
        let state = if self.overlay { display_state(game, !session.opening_done) } else { DisplayState::Hidden };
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
