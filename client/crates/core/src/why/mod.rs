//! The reasons the overlay shows: the account of a score, a phrase per reason code from the locale
//! files and the facts beside them. A code without a phrase keeps the backend's message.

mod account;
mod notes;
mod phrase;
mod points;
#[cfg(test)]
mod tests;

use serde::Serialize;

pub use self::{
    account::{Account, Cause, Row, bars},
    notes::{Note, augment_notes, item_notes},
    phrase::phrase,
    points::Points,
};
use crate::{
    api::{EntityKind, LiveMapping},
    i18n::{Locale, rounds_to_zero},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Tone {
    Up,
    Down,
    Zero,
    /// The data cannot decide.
    Tie,
    Muted,
    Plain,
}

/// True when a logit delta moves less than the overlay shows (`|points| < 0.05`).
pub fn pp_rounds_to_zero(delta_logit: f64) -> bool {
    rounds_to_zero(delta_logit * 25.0, 1)
}

#[derive(Debug, Clone, Copy)]
pub struct Names<'a> {
    pub mapping: &'a LiveMapping,
    pub locale: Locale,
}

impl Names<'_> {
    /// Display name and optional icon for the requested entity type.
    pub fn of(&self, id: &str, kind: EntityKind) -> (String, Option<String>) {
        let lang = self.locale.backend();
        match kind {
            EntityKind::Augment => (self.mapping.augment_name(id, lang), self.mapping.augment_icons.get(id).cloned()),
            EntityKind::Item => (self.mapping.item_name(id, lang), self.mapping.icon(id).map(str::to_owned)),
        }
    }
}
