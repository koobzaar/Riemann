//! The Arena snapshot sent to the evaluator and the structured gains it returns.
//! Player identities are used by the parser only and never cross this boundary.

pub mod board;
pub mod hud;
mod live;
mod names;
#[cfg(test)]
mod tests;
mod tracking;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::api::lenient;
pub(crate) use live::parse;
pub(crate) use names::without_heading;
pub(crate) use tracking::Tracker;
pub use tracking::{Input, ResultData};

/// The slots the scoreboard draws for each player.
pub const MAX_AUGMENTS: usize = 6;

/// The augments a player can hold: with these, an offer only levels them up. Round 8 brings a fifth.
const fn picks(round: u32) -> usize {
    if round >= 8 { 5 } else { 4 }
}

const MAX_SEEN_ITEMS: usize = 256;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Preparation,
    Combat,
    #[default]
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Player {
    pub champion: String,
    pub team: Option<String>,
    pub level: u64,
    pub kills: u64,
    pub deaths: u64,
    pub assists: u64,
    pub items: Vec<u32>,
    /// Another player's, as last seen on the scoreboard.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub augments: BTreeMap<String, u8>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Stats {
    pub max_health: f64,
    pub current_health: Option<f64>,
    pub armor: f64,
    pub magic_resist: f64,
    pub attack_damage: f64,
    pub ability_power: f64,
    pub attack_speed: f64,
    pub ability_haste: f64,
    pub lethality: f64,
    pub armor_pen_pct: f64,
    pub magic_pen_flat: f64,
    pub magic_pen_pct: f64,
    pub crit_chance: f64,
    pub crit_damage: f64,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct History {
    pub purchased_anvils: u32,
    pub shard_count: u32,
    pub shard_stats: BTreeMap<String, f64>,
    pub shardholder: f64,
    pub seen_items: Vec<u32>,
    pub shop_purchase: bool,
}

impl History {
    /// What is known from before with what one reading of the inventory tells. Anvils in the
    /// inventory only count when there are more of them than ever counted.
    pub(crate) fn and_then(mut self, reading: &Self) -> Self {
        self.shop_purchase |= reading.shop_purchase;
        for &item in &reading.seen_items {
            if self.seen_items.len() < MAX_SEEN_ITEMS && !self.seen_items.contains(&item) {
                self.seen_items.push(item);
            }
        }
        self.purchased_anvils = self.purchased_anvils.max(reading.purchased_anvils);
        self
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize)]
pub struct Card {
    pub title: String,
    pub description: String,
    pub rarity: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Request {
    pub players: Vec<Player>,
    pub active_index: usize,
    pub stats: Stats,
    pub gold: f64,
    pub phase: Phase,
    pub round: u32,
    pub next_team: Option<String>,
    pub team_health: BTreeMap<String, u32>,
    pub augments: BTreeMap<String, u8>,
    pub history: History,
    /// The cards on screen as read; only the analysis fills it in.
    pub offer: Option<Vec<Card>>,
    /// The cards are augments of the player, who gives up the one picked.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub removal: bool,
    pub rerolls: Option<u32>,
    pub locale: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Augment,
    Legendary,
    Prismatic,
    Stat,
    Unreadable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    New,
    Upgrade,
    Shard,
    Shardholder,
    Buy,
    Item,
    Swap,
    Remove,
}

/// A number of the player's screen before and after a choice. The game counts nothing of it above the limit.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Change {
    pub stat: String,
    pub before: f64,
    pub after: f64,
    pub limit: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Choice {
    pub id: String,
    pub name: String,
    pub index: Option<usize>,
    pub level: Option<u8>,
    pub rarity: Option<String>,
    pub action: Action,
    pub reason: String,
    pub score: f64,
    pub ehp_pct: f64,
    pub damage_pct: f64,
    pub stats: BTreeMap<String, f64>,
    /// What a stat shard changes, and the gold that one brings until the match ends.
    #[serde(default)]
    pub changes: Vec<Change>,
    #[serde(default)]
    pub gold: Option<f64>,
    pub bonus: Option<f64>,
    pub cost: u32,
    pub sell: Option<String>,
    pub refund: u32,
    pub loss: u32,
    /// Top-4 points against an average fresh card of the same kind (offers) or against not buying.
    #[serde(default)]
    pub top4: Option<f64>,
    /// The observation behind an empirical estimate: points above the champion's most picked
    /// peers of the same rarity, the top-4 rate and its games.
    #[serde(default)]
    pub observed: Option<f64>,
    #[serde(default)]
    pub rate: Option<f64>,
    #[serde(default)]
    pub games: u32,
    #[serde(default)]
    pub basis: Option<String>,
    /// OP.GG's average place and 1st-place rate for an item on this champion.
    #[serde(default)]
    pub avg_place: Option<f64>,
    #[serde(default)]
    pub first_place: Option<f64>,
}

/// The champion's most successful observed core build that the owned items still allow.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Route {
    pub items: Vec<String>,
    pub games: u32,
    pub top4: Option<f64>,
    pub avg_place: Option<f64>,
}

/// OP.GG's Arena line for the champion and patch. Rates are fractions.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ChampionStats {
    pub avg_place: f64,
    pub first_place: f64,
    pub top4: f64,
    pub pick: f64,
    pub ban: f64,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Threat {
    pub next_team: Option<String>,
    pub weights: BTreeMap<String, f64>,
    pub physical: f64,
    pub magic: f64,
    #[serde(default, rename = "true", deserialize_with = "lenient")]
    pub true_damage: f64,
    /// How much the likely opponents heal, from 0 to 1.
    #[serde(default, deserialize_with = "lenient")]
    pub sustain: f64,
    /// The share of the likely opponents who hold an item that cuts healing.
    #[serde(default, deserialize_with = "lenient")]
    pub anti_heal: f64,
    pub lethality: f64,
    pub magic_pen_flat: f64,
    pub armor_pen_pct: f64,
    pub magic_pen_pct: f64,
    pub uncertain: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Run {
    pub active: bool,
    pub eligible: bool,
    pub purchased_anvils: u32,
    pub shardholder: f64,
    pub anvil_cost: u32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Decision {
    pub snapshot_id: String,
    pub phase: Phase,
    pub round: u32,
    pub kind: Option<Kind>,
    pub ranked: Vec<Choice>,
    /// Offered cards without a reading: the ranking of the others is not complete.
    #[serde(default)]
    pub unreadable: Vec<usize>,
    /// The cards are of the crafting round or of a guest's vote, which nothing scores.
    #[serde(default)]
    pub event: bool,
    pub reroll: bool,
    /// What a reroll of the best card alone leaves on average, in `score` units.
    #[serde(default)]
    pub reroll_bar: Option<f64>,
    /// What rerolling the other two cards first adds to the best one, on average.
    #[serde(default)]
    pub reroll_others: Option<f64>,
    /// The shards of stats from best to worst, when anvils are what is left to buy.
    #[serde(default)]
    pub shards: Vec<Choice>,
    pub shop: Vec<Choice>,
    pub swap: Option<Choice>,
    #[serde(default)]
    pub next_buy: Option<Choice>,
    #[serde(default)]
    pub boots: Option<Choice>,
    #[serde(default)]
    pub route: Option<Route>,
    #[serde(default)]
    pub champion: Option<ChampionStats>,
    pub run: Run,
    pub threat: Threat,
}

impl Decision {
    /// Whether the offered card at `index` came to nothing.
    pub(crate) fn unread(&self, index: usize) -> bool {
        !self.event && (self.kind == Some(Kind::Unreadable) || self.unreadable.contains(&index))
    }
}
