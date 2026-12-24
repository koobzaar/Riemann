//! Who the player is up against: what they deal, what they pierce and what armor is worth.

use serde::Serialize;

use super::{
    panel::{Tile, Tiles},
    piece::{Pen, Piece},
};
use crate::{
    analysis::Matchup,
    api::{DamageType, DefenseEnemy},
    i18n::Sign,
    why::Tone,
};

/// A champion of the enemy team in a row of portraits.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Face {
    pub piece: Piece,
    pub detail: String,
    /// It pierces what the player builds.
    pub alert: bool,
}

/// An opponent with a row of its own: what it holds.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Foe {
    pub piece: Piece,
    pub detail: String,
    pub items: Vec<Piece>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Share {
    pub label: String,
    pub percent: u32,
}

/// What a resistance of the player is worth after their penetration.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Worth {
    pub label: String,
    pub before: String,
    pub after: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Alert {
    pub piece: Option<Piece>,
    pub title: String,
    pub text: String,
    pub tone: Tone,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Against {
    pub title: String,
    pub sure: String,
    pub faces: Vec<Face>,
    pub foes: Vec<Foe>,
    pub mix: Vec<Share>,
    pub worth: Vec<Worth>,
    pub alerts: Vec<Alert>,
    pub note: Option<String>,
}

/// Shares of a whole as percents that add up to 100.
pub(super) fn shares(parts: &[(&str, f64)], pen: Pen<'_>) -> Vec<Share> {
    let total: f64 = parts.iter().map(|(_, share)| share.max(0.0)).sum();
    if !total.is_finite() || total <= 0.0 {
        return Vec::new();
    }
    let (mut sum, mut shown) = (0.0, 0);
    parts
        .iter()
        .map(|(key, share)| {
            sum += share.max(0.0);
            let upto = (sum / total * 100.0).round() as u32;
            let percent = upto - shown;
            shown = upto;
            Share { label: pen.l.t(key).to_owned(), percent }
        })
        .collect()
}

/// Less than 5% apart. Exactly 5% is not a tie, also through float noise (0.0002 vs 0.00019).
fn tie(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.05 * a.max(b) * (1.0 - 1e-9)
}

/// The three ways to survive, each with its value per gold beside Health's.
pub(super) fn defense(matchup: &Matchup, pen: Pen<'_>) -> Tiles {
    let l = pen.l;
    let worth = &matchup.defense;
    let values = [
        ("defense.armor", worth.value_armor),
        ("defense.health", worth.value_health),
        ("defense.magic_resist", worth.value_mr),
    ];
    let top = values.iter().map(|(_, value)| *value).fold(0.0, f64::max);
    let best = |value: f64| value == top || tie(value, top);
    let leaders: Vec<String> =
        values.iter().filter(|(_, value)| best(*value)).map(|(key, _)| l.t(key).to_owned()).collect();
    let key = match leaders.len() {
        1 => "defense.leads",
        2 => "defense.tied",
        _ => "defense.all_tied",
    };
    Tiles {
        title: l.tf(key, &[("stat", &pen.list(&leaders))]),
        text: String::new(),
        tiles: values
            .iter()
            .map(|(key, value)| Tile {
                label: l.t(key).to_owned(),
                value: format!("{}×", l.number(value / worth.value_health, 1, Sign::Negative)),
                best: best(*value),
            })
            .collect(),
    }
}

/// The best way to survive, in two words, for the bar.
pub(super) fn chip(matchup: &Matchup, pen: Pen<'_>) -> Option<(String, String)> {
    defense(matchup, pen).tiles.into_iter().find(|tile| tile.best).map(|tile| (tile.label, tile.value))
}

/// What somebody ignores of the resistances they hit.
pub(super) struct Penetration {
    pub armor_share: f64,
    pub lethality: f64,
    pub magic_share: f64,
    pub magic_flat: f64,
}

impl Penetration {
    const fn of(enemy: &DefenseEnemy) -> Self {
        Self {
            armor_share: enemy.armor_pen_pct,
            lethality: enemy.lethality,
            magic_share: enemy.magic_pen_pct,
            magic_flat: enemy.magic_pen_flat,
        }
    }

    /// Each kind in few words; `None` without any.
    pub fn parts(&self, pen: Pen<'_>) -> Option<Vec<String>> {
        let whole = |value: f64| pen.l.number(value, 0, Sign::Negative);
        let parts: Vec<String> = [
            (self.armor_share, "against.pierces_armor", pen.percent(self.armor_share)),
            (self.lethality, "against.lethality", whole(self.lethality)),
            (self.magic_share, "against.pierces_magic", pen.percent(self.magic_share)),
            (self.magic_flat, "against.magic_pen", whole(self.magic_flat)),
        ]
        .into_iter()
        .filter(|(amount, ..)| amount.is_finite() && *amount > 0.0)
        .map(|(_, key, value)| pen.l.tf(key, &[("value", &value)]))
        .collect();
        (!parts.is_empty()).then_some(parts)
    }
}

fn deals(damage: DamageType) -> &'static str {
    match damage {
        DamageType::Physical => "defense.physical",
        DamageType::Magic => "defense.magic",
        DamageType::Mixed => "defense.mixed",
        DamageType::Unknown => "defense.unknown",
    }
}

pub(super) fn enemies(matchup: &Matchup, pen: Pen<'_>) -> Against {
    let l = pen.l;
    let defense = &matchup.defense;
    let faces: Vec<Face> = defense
        .enemies
        .iter()
        .map(|enemy| {
            let pierces = Penetration::of(enemy).parts(pen).map(|parts| parts.join(" "));
            Face {
                piece: pen.champion(&enemy.champion_id, &enemy.display_name),
                alert: pierces.is_some(),
                detail: pierces.unwrap_or_else(|| l.t(deals(enemy.damage_type)).to_owned()),
            }
        })
        .collect();
    let number = |value: f64| l.number(value, 0, Sign::Negative);
    let worth = matchup
        .stats
        .iter()
        .flat_map(|stats| {
            [
                ("against.your_armor", stats.armor, defense.effective_armor),
                ("against.your_magic_resist", stats.magic_resist, defense.effective_mr),
            ]
        })
        // Only what they pierce: a resistance worth what it says needs no line.
        .filter(|(_, before, after)| number(*before) != number(*after) && after < before)
        .map(|(key, before, after)| Worth { label: l.t(key).to_owned(), before: number(before), after: number(after) })
        .collect();
    Against {
        title: l.t("against.title").to_owned(),
        sure: String::new(),
        note: (!faces.is_empty() && !faces.iter().any(|face| face.alert))
            .then(|| l.t("against.none_pierce").to_owned()),
        faces,
        foes: Vec::new(),
        mix: shares(
            &[("defense.physical", defense.physical_share), ("defense.magic", 1.0 - defense.physical_share)],
            pen,
        ),
        worth,
        alerts: Vec::new(),
    }
}
