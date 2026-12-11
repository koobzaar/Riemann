//! The bottom of the Build panel: alternatives, boots and the defense row.

use serde::Serialize;

use super::tile::Tile;
use crate::{
    analysis::{ItemRow, Items},
    i18n::Locale,
    why::Tone,
};

const CHOICES: usize = 2;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Choice {
    pub tile: Tile,
    pub stat: Option<(String, Tone)>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BootsLine {
    pub tile: Tile,
    pub title: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Boots {
    None,
    /// The row is free (the build picker): label, tile and name on the left.
    Named {
        label: String,
        tile: Tile,
    },
    /// Beside the alternatives, on the right.
    Compact {
        label: String,
        tile: Tile,
    },
    /// Statistics and the matchup disagree: one line each, with why.
    Split {
        lines: Vec<BootsLine>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DefenseChipView {
    pub tile: Tile,
    pub ratio: String,
    pub best: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DefenseRow {
    pub context: String,
    pub label: String,
    pub chips: Vec<DefenseChipView>,
    /// Hovering the row shows this, titled by the verdict line.
    pub ledger: (String, crate::analysis::Ledger),
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Footer {
    pub or_label: String,
    pub choices: Vec<Choice>,
    pub boots: Boots,
    pub defense: Option<DefenseRow>,
}

impl Footer {
    pub fn is_empty(&self) -> bool {
        self.choices.is_empty() && self.boots == Boots::None && self.defense.is_none()
    }
}

/// A win-rate delta's colour: a gain, a loss, or the close call's.
pub(super) fn delta_tone(row: &ItemRow, tied: bool) -> Tone {
    match &row.stats {
        _ if tied => Tone::Tie,
        Some(stats) if !stats.delta.is_finite() => Tone::Zero,
        Some(stats) if stats.delta < 0.0 => Tone::Down,
        _ => Tone::Up,
    }
}

pub(super) fn footer(items: &Items, locale: Locale) -> Footer {
    let legacy_post_core = items.post_core && items.target_items <= crate::analysis::CORE_ITEMS;
    let show_choices = items.builds.is_empty() && !legacy_post_core && !items.complete;
    let tied_with = items.shop.first().and_then(|first| first.tie_with.as_deref()).map(|t| t.id.as_str());
    let choices = if show_choices { items.shop.iter().skip(1).take(CHOICES).collect() } else { Vec::new() };
    let choices = choices
        .into_iter()
        .map(|row| Choice {
            tile: Tile::of(row),
            stat: row.stats.as_ref().map(|s| (s.points.clone(), delta_tone(row, tied_with == Some(row.id.as_str())))),
        })
        .collect();
    Footer {
        or_label: locale.t(if items.shop.len() == 2 { "graph.single" } else { "graph.alts" }).to_owned(),
        choices,
        boots: boots(items, locale),
        defense: items.defense.as_ref().map(|d| DefenseRow {
            label: d.summary.clone(),
            context: d.context.clone(),
            chips: d
                .chips
                .iter()
                .map(|chip| {
                    let tile = Tile::of(&chip.item);
                    DefenseChipView {
                        tile: if chip.best { tile.ring(Tone::Gold) } else { tile },
                        ratio: chip.ratio.clone(),
                        best: chip.best,
                    }
                })
                .collect(),
            ledger: (d.line.clone(), d.ledger.clone()),
        }),
    }
}

fn boots(items: &Items, locale: Locale) -> Boots {
    let Some(first) = items.boots.first() else {
        return Boots::None;
    };
    let label = locale.t("ui.stat_boots").to_owned();
    match &items.matchup_boot {
        Some(matchup) => Boots::Split {
            lines: [("ui.stat_boots", first), ("ui.matchup_boots", matchup)]
                .into_iter()
                .map(|(key, row)| BootsLine {
                    tile: Tile::of(row),
                    title: format!("{} · {}", locale.t(key), row.name),
                    reason: row.reason.clone(),
                })
                .collect(),
        },
        None if !items.builds.is_empty() => Boots::Named { label, tile: Tile::of(first) },
        None => Boots::Compact { label, tile: Tile::of(first) },
    }
}
