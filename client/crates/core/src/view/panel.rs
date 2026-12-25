//! The parts of the Build panel, the same in every mode: the strip while fighting, the picker of
//! the opening, and what to buy now, instead and after.

use serde::Serialize;

use super::{
    against::Against,
    gold::GoldLine,
    piece::{Coin, Piece, Slot, Spread},
    why::WhyCard,
};
use crate::why::Tone;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PanelView {
    /// On the tab.
    pub title: String,
    /// The button that lets go of the player's build, or takes back the one let go last.
    pub switch_build: Option<String>,
    pub body: Body,
    /// On the tab of the reasons and the enemies. Empty in the strip.
    pub details: String,
    /// Why each item of the panel, the one it leads with first. Empty in the strip.
    pub why: Vec<WhyCard>,
    pub against: Option<Against>,
}

impl PanelView {
    /// The strip says no more than what to buy next.
    pub(super) fn folded(title: String, body: Body) -> Self {
        Self { title, switch_build: None, body, details: String::new(), why: Vec::new(), against: None }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "layout", rename_all = "snake_case")]
pub enum Body {
    /// The panel closed.
    Strip(Box<Strip>),
    Picker(Box<Picker>),
    Track(Box<Track>),
    Empty {
        text: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Strip {
    pub slot: Option<Slot>,
    pub title: String,
    pub detail: String,
    /// The gold for it is there.
    pub ready: bool,
    /// The best way to survive: its name and value.
    pub chip: Option<(String, String)>,
    /// The build has just changed by itself.
    pub note: Option<Note>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Mark {
    Plain,
    /// Not allowed any more.
    Refused,
    /// Not allowed yet.
    Waiting,
}

/// Something that happened to the build, and what the player can do about it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Note {
    pub piece: Option<Piece>,
    pub mark: Mark,
    pub title: String,
    pub text: String,
    pub action: Option<Action>,
}

/// Makes `item` the next to buy; `None` goes back to the suggestion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Action {
    pub label: String,
    pub item: Option<String>,
}

/// Something to buy before the item the panel leads with.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct First {
    pub slot: Slot,
    pub title: String,
    pub name: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Hero {
    pub slot: Slot,
    /// Empty when nothing backs a number.
    pub value: String,
    pub tone: Tone,
    pub unit: String,
    pub gold: Option<GoldLine>,
    pub reason: String,
    pub tie: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SaleView {
    pub sell: Piece,
    pub buy: Slot,
    pub value: String,
    pub tone: Tone,
    pub title: String,
    pub text: String,
    pub gold: Option<GoldLine>,
}

/// Arena's run of anvils alone.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Anvils {
    pub title: String,
    pub text: String,
    pub done: u32,
    pub target: u32,
    pub count: String,
    pub detail: String,
}

/// What the panel leads with.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Main {
    Buy(Hero),
    Sale(SaleView),
    Anvils(Anvils),
    /// Nothing to buy.
    Rest {
        title: String,
        text: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Rival {
    pub piece: Piece,
    pub coin: Option<Coin>,
    pub detail: String,
    pub value: String,
    /// What the value counts, where the rows of the list count different things.
    pub unit: String,
    pub tone: Tone,
    pub spread: Option<Spread>,
}

/// Where a list of rivals draws its zero and the number to beat.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Axis {
    pub zero: f64,
    pub best: f64,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Rivals {
    pub title: String,
    pub axis: Option<Axis>,
    pub rows: Vec<Rival>,
    /// Clicking one makes it the next to buy.
    pub pickable: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Step {
    pub piece: Piece,
    pub coin: Option<Coin>,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Steps {
    pub title: String,
    pub rows: Vec<Step>,
    pub pickable: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Tile {
    pub label: String,
    pub value: String,
    pub best: bool,
}

/// Three numbers side by side under a sentence.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Tiles {
    pub title: String,
    pub tiles: Vec<Tile>,
    pub text: String,
}

/// The augments the player holds.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Held {
    pub text: String,
    /// Each with its level, where there are levels.
    pub pieces: Vec<(Piece, String)>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Track {
    /// The six slots of the build, boots last.
    pub slots: Vec<Slot>,
    /// How the build has done in other matches.
    pub record: Option<String>,
    pub notes: Vec<Note>,
    pub first: Option<First>,
    pub main: Main,
    pub rivals: Vec<Rivals>,
    pub sales: Vec<SaleView>,
    pub later: Option<Steps>,
    pub boots: Vec<Step>,
    pub tiles: Option<Tiles>,
    pub held: Option<Held>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BuildCard {
    /// Clicking the card picks this build.
    pub ids: Vec<String>,
    pub name: String,
    pub detail: String,
    pub value: String,
    pub tone: Tone,
    pub slots: Vec<Slot>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Picker {
    pub text: String,
    pub first: Option<First>,
    pub notes: Vec<Note>,
    pub builds: Vec<BuildCard>,
    pub boots: Vec<Step>,
    pub tiles: Option<Tiles>,
}
