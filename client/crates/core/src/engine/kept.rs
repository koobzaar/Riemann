//! What the player picked, kept past the end of a session: the app or the game's window restarted
//! in the middle of a match, or the game did not answer for a while.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{Effect, Engine, FirstLegendary};
use crate::{
    api::{AugmentBindings, GameMode},
    arena::History,
    game::Match,
};

/// Two readings that put the start of their matches this close are of one match. The clocks
/// drift apart while the game loads or lags; the next match starts minutes later.
const SAME_START_S: f64 = 30.0;
/// The start is saved again once it moved this far.
const START_DRIFT_S: f64 = 5.0;

/// What the player told the app in a match.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Picks {
    pub chosen: Vec<String>,
    /// Those of `chosen` that a press told, in Mayhem.
    pub learned: Vec<String>,
    pub first_legendary: FirstLegendary,
    pub binding: Option<AugmentBindings>,
    pub selected_core_build: Option<Vec<String>>,
    /// The build let go last, to take back.
    pub released: Option<Vec<String>>,
    pub opening_done: bool,
    /// The item to buy next as the player wants it, whatever ranks first.
    pub wanted: Option<String>,
}

/// The picks of one match and what tells the match. It names no player.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Kept {
    mode: GameMode,
    champion: String,
    /// When the game's clock read zero, in the time `Engine::handle` is given.
    began: f64,
    picks: Picks,
    arena: Option<ArenaPicks>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct ArenaPicks {
    augments: BTreeMap<String, u8>,
    history: History,
}

impl Kept {
    fn is_of(&self, mode: GameMode, began: f64) -> bool {
        self.mode == mode && (self.began - began).abs() <= SAME_START_S
    }

    /// The champion played, if it tells of the match that began then.
    pub(super) fn champion_of(&self, mode: GameMode, began: f64) -> Option<&str> {
        self.is_of(mode, began).then_some(&self.champion)
    }

    fn holds(&self, game: &Match, began: f64, picks: &Picks) -> bool {
        let arena = match (&self.arena, &game.arena) {
            (Some(kept), Some(now)) => kept.augments == now.augments && kept.history == now.history,
            (None, None) => true,
            (Some(_), None) | (None, Some(_)) => false,
        };
        arena
            && self.mode == game.mode
            && self.champion == game.alias
            && (self.began - began).abs() <= START_DRIFT_S
            && self.picks == *picks
    }
}

impl Engine {
    /// Goes on with the match `kept` tells of, if it is still being played.
    pub fn resuming(self, kept: Option<Kept>) -> Self {
        Self { kept, ..self }
    }

    /// The first reading of a match brings back what was picked in it before.
    pub(super) fn resume(&mut self, game: &mut Match) {
        let Some(kept) = self.kept.as_ref().filter(|kept| kept.is_of(game.mode, self.session.began)) else {
            return;
        };
        self.session.picks.clone_from(&kept.picks);
        if let (Some(arena), Some(now)) = (&kept.arena, game.arena.as_deref_mut()) {
            now.augments.clone_from(&arena.augments);
            now.history = arena.history.clone().and_then(&now.history);
        }
    }

    /// Hands the picks out to be saved when they changed.
    pub(super) fn keep(&mut self, effects: &mut Vec<Effect>) {
        let session = &self.session;
        let Some(game) = &session.game else { return };
        if self.kept.as_ref().is_some_and(|kept| kept.holds(game, session.began, &session.picks)) {
            return;
        }
        let kept = Kept {
            mode: game.mode,
            champion: game.alias.clone(),
            began: session.began,
            picks: session.picks.clone(),
            arena: game
                .arena
                .as_ref()
                .map(|now| ArenaPicks { augments: now.augments.clone(), history: now.history.clone() }),
        };
        effects.push(Effect::Keep(Box::new(kept.clone())));
        self.kept = Some(kept);
    }
}
