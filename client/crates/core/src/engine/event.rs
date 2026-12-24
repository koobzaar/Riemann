//! What the engine takes in (`Event`, the player's `Command`s) and hands out (`Effect`).

use riemann_vision::{Panel, Size};
use serde_json::Value;

use super::{CaptureOrder, Controls, Kept};
use crate::{
    analysis::{Analysis, AnalysisError, Work},
    i18n::Locale,
    source::SourceError,
    view::{DesignPoint, View},
};

/// The League window, as the tracker sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Window {
    /// Identity of the window and its process: a new one is a new game client.
    pub id: u64,
    /// In the foreground and not minimized.
    pub focused: bool,
    /// The language the game shows its texts in, from its client settings; `None` when
    /// unknown or not one the client has, and then the player's language is read.
    pub language: Option<Locale>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Capture {
    Arena {
        client: Size,
        panel: Panel,
        hud: std::sync::Arc<crate::arena::hud::Hud>,
    },
    /// The Arena scoreboard (Tab) covers the screen; `board` when it was read this time.
    Board {
        client: Size,
        board: Option<std::sync::Arc<riemann_vision::board::Board>>,
    },
    Seen {
        client: Size,
        panel: Panel,
    },
    /// The grab failed this time; the screen is probably unchanged.
    Missed,
    /// The window moved, lost focus or got covered while grabbing.
    Unusable,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    /// The player's overlay switch (saved in the settings, which own its value).
    Overlay(bool),
    /// The backend URL changed: its catalog and rankings belong to another server.
    BackendChanged,
    TogglePanel,
    ConfirmMayhem(bool),
    /// The player typed the title of this card (`OfferedCard::card`).
    Correct {
        card: u64,
        text: String,
    },
    /// The augments already picked, by id or name.
    Chosen(Vec<String>),
    /// Weapon of Destiny's item, by id or name; empty for the mode's default.
    Bind(String),
    SelectBuild(Vec<String>),
    /// Lets go of the build picked, or takes back the one let go last.
    SwitchBuild,
    /// The item the player wants next; `None` goes back to the one the backend ranks first.
    Want(Option<String>),
    Locale(Locale),
}

#[derive(Debug)]
pub enum Event {
    /// The primary button went down over the game while cards were on offer.
    Press(DesignPoint),
    Window(Option<Window>),
    Game(Result<Value, SourceError>),
    /// A grab, with the `CaptureOrder::game` it was ordered in.
    Capture(u64, Capture),
    Analyzed(u64, Result<Box<Analysis>, AnalysisError>),
    /// The answer to `Effect::CheckHealth(asked)`: the backend's catalog snapshot, `None` when
    /// it did not answer.
    Health(u64, Option<String>),
    Command(Command),
    /// The title reader for the language last asked for is loaded.
    ReaderReady,
    Tick,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    /// The backend moved to another catalog snapshot: drop the cached one (before analyzing).
    ForgetCatalog,
    /// Every one is answered with `Event::Analyzed`, stale or not: the engine counts them.
    Analyze(Box<Work>),
    /// Asks the backend for its snapshot; the number comes back with the answer, so one from a
    /// backend since replaced is not taken for the new one's.
    CheckHealth(u64),
    Render(Box<View>),
    Controls(Controls),
    Capture(CaptureOrder),
    /// The card titles are in this language: read them with its OCR language.
    Reading(Locale),
    /// Save this for `Engine::resuming`, in place of what was saved before.
    Keep(Box<Kept>),
}
