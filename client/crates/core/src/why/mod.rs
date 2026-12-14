//! The reasons the overlay shows: a phrase per reason code from the locale
//! files, the full score ledger of an item, the synergies of an augment card and the defense
//! ledger. A code without a phrase keeps the backend's message and shows the code.

mod augment;
mod defense;
mod item;
mod phrase;
mod power;
#[cfg(test)]
mod tests;

use serde::Serialize;

pub use self::{
    augment::{augment_reasons, augment_synergies},
    defense::defense_ledger,
    item::{item_ledger, item_ledger_with_power},
    phrase::phrase,
    power::{percent, power_lines},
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
    Tie,
    Muted,
    Plain,
    /// The first place, the next step.
    Gold,
    /// The first place's name and the item to buy now.
    Bright,
    /// A neutral ring: an alternative build, an owned item to sell.
    Silver,
}

impl Tone {
    /// The tone of a score term shown with two decimals.
    pub fn of(value: f64) -> Self {
        if !value.is_finite() || rounds_to_zero(value, 2) {
            Self::Zero
        } else if value > 0.0 {
            Self::Up
        } else {
            Self::Down
        }
    }

    /// The tone of a logit delta shown as win-rate percentage points (1 decimal).
    pub fn of_pp(delta_logit: f64) -> Self {
        if !delta_logit.is_finite() || pp_rounds_to_zero(delta_logit) {
            Self::Zero
        } else if delta_logit > 0.0 {
            Self::Up
        } else {
            Self::Down
        }
    }
}

/// Convert a logit delta at a 50% baseline into additive win-rate percentage points (`0.04 logit = +1.0 pp`).
pub fn logit_pp(locale: Locale, delta_logit: f64) -> String {
    locale.points(delta_logit * 0.25)
}

/// True when a logit delta rounds to `0.0 pp` at one decimal place (`|delta_pp| < 0.05 pp`).
pub fn pp_rounds_to_zero(delta_logit: f64) -> bool {
    rounds_to_zero(delta_logit * 25.0, 1)
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
pub struct WhyLine {
    pub text: String,
    pub value: String,
    pub tone: Tone,
    pub icon_url: Option<String>,
    /// Drawn in a neutral square when there is no icon.
    pub letter: String,
    /// Shown, greyed, when no phrase names the reason.
    pub code: String,
}

impl WhyLine {
    pub fn new(text: impl Into<String>, value: impl Into<String>, tone: Tone) -> Self {
        Self {
            text: text.into(),
            value: value.into(),
            tone,
            icon_url: None,
            letter: String::new(),
            code: String::new(),
        }
    }

    pub fn muted(text: impl Into<String>) -> Self {
        Self::new(text, "", Tone::Muted)
    }

    fn with_icon(mut self, icon_url: Option<String>, name: &str) -> Self {
        self.icon_url = icon_url;
        self.letter = first_letter(name);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
pub struct WhySection {
    pub title: String,
    pub total: String,
    pub lines: Vec<WhyLine>,
}

impl WhySection {
    fn new(title: impl Into<String>, total: impl Into<String>, lines: Vec<WhyLine>) -> Self {
        Self { title: title.into(), total: total.into(), lines }
    }
}

pub(crate) fn first_letter(name: &str) -> String {
    name.chars().next().map(String::from).unwrap_or_default()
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
