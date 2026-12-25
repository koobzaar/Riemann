//! What the engine takes in (`Event`, the player's `Command`s) and hands out (`Effect`).

use riemann_vision::{Panel, Size};
use serde_json::Value;

use super::{CaptureOrder, Controls, Kept};
use crate::{
    analysis::{Analysis, AnalysisError, Work},
    api,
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
    TogglePanel,
    /// The player typed the title of this card (`UnreadCard::card`).
    Correct {
        card: u64,
        text: String,
    },
    /// An augment the player holds: its id or name, with ` +2` after it for its level in Arena.
    AddAugment(String),
    /// The id of an augment the player does not hold.
    RemoveAugment(String),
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
    /// The cursor moved while cards were on offer, in a game that hides the mouse buttons. `None`
    /// once a button or the end of the offer makes it say nothing.
    Point(Option<DesignPoint>),
    Window(Option<Window>),
    Game(Result<Value, SourceError>),
    /// A grab, with the `CaptureOrder::game` it was ordered in.
    Capture(u64, Capture),
    Analyzed(u64, Result<Box<Analysis>, AnalysisError>),
    /// The answer to `Effect::CheckHealth`; `None` when the backend did not answer.
    Health(Option<api::Health>),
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
    /// Asks the backend for its snapshot.
    CheckHealth,
    Render(Box<View>),
    Controls(Box<Controls>),
    Capture(CaptureOrder),
    /// The card titles are in this language: read them with its OCR language.
    Reading(Locale),
    /// Save this for `Engine::resuming`, in place of what was saved before.
    Keep(Box<Kept>),
}
