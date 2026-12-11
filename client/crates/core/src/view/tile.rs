//! An item drawn on the panel: its icon (or initial), its place in the build and its hover card.

use serde::Serialize;

use crate::{
    analysis::{ItemRow, Ledger, TEAR_ID},
    why::{Tone, first_letter},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Step {
    Owned,
    /// Buy now: a gold ring that breathes.
    Next,
    /// Still ahead: dimmed.
    Future,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Tile {
    pub id: String,
    pub name: String,
    pub reason: String,
    pub delta: Option<f64>,
    pub icon: Option<String>,
    /// Drawn when there is no icon.
    pub letter: String,
    /// The Tear of the Goddess is a circle, apart from the item squares.
    pub coin: bool,
    pub step: Option<Step>,
    pub ring: Option<Tone>,
    /// Hovering shows it; the title names the tile (the defense line names its chip row).
    pub ledger: Option<(String, Ledger)>,
}

impl Tile {
    pub fn of(row: &ItemRow) -> Self {
        Self {
            id: row.id.clone(),
            name: row.name.clone(),
            reason: row.reason.clone(),
            delta: row.stats.as_ref().map(|s| s.delta),
            icon: row.icon.clone(),
            letter: first_letter(&row.name),
            coin: row.id == TEAR_ID,
            step: None,
            ring: None,
            ledger: row.ledger.clone().map(|ledger| (row.name.clone(), ledger)),
        }
    }

    pub fn step(self, step: Step) -> Self {
        Self { step: Some(step), ..self }
    }

    /// Drawn as a circle: the Tear, and every starter of a build card.
    pub fn coin(self) -> Self {
        Self { coin: true, ..self }
    }

    pub fn ring(self, ring: Tone) -> Self {
        Self { ring: Some(ring), ..self }
    }
}
