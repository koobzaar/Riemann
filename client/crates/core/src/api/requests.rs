//! Request bodies for the backend's request models.

use serde::{Deserialize, Serialize};

use super::GameMode;

/// Weapon of Destiny's bound item. Only `Locked` names one: the backend refuses any other mix.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "weapon_of_destiny_state", rename_all = "snake_case")]
pub enum AugmentBindings {
    /// The backend infers it from the inventory.
    Auto,
    Locked {
        weapon_of_destiny_item_id: String,
    },
    SoldOrUnknown,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Player {
    pub champion_id: Option<String>,
    pub item_ids: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct BasicAttackStats {
    pub attack_damage: f64,
    pub attack_speed: f64,
    pub crit_chance: f64,
    pub crit_damage: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct PlayerStats {
    pub armor: f64,
    pub magic_resist: f64,
    pub max_health: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub basic_attack: Option<BasicAttackStats>,
}

/// The scale that orders an answer. The backend sends both scales whichever it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ScoringMode {
    /// The overlay leads with the win rate, so its lists must be in that order.
    Winrate,
}

/// What every recommendation request shares.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Context {
    pub scoring_mode: ScoringMode,
    pub mode: GameMode,
    pub champion_id: String,
    pub chosen_augments: Vec<String>,
    pub current_items: Vec<String>,
    pub locale: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub observed_crit_chance: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub augment_bindings: Option<AugmentBindings>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enemies: Option<Vec<Player>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allies: Option<Vec<Player>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub player_stats: Option<PlayerStats>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_gold: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemPool {
    All,
    Shop,
    Boots,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ItemsRequest<'a> {
    #[serde(flatten)]
    pub context: &'a Context,
    pub top_k: u32,
    pub item_pool: ItemPool,
    #[serde(skip_serializing_if = "is_zero")]
    pub plan_depth: u32,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub continue_after_core: bool,
    #[serde(skip_serializing_if = "<[_]>::is_empty")]
    pub selected_core_build: &'a [String],
}

impl<'a> ItemsRequest<'a> {
    pub fn new(context: &'a Context, item_pool: ItemPool) -> Self {
        Self { context, top_k: 5, item_pool, plan_depth: 0, continue_after_core: false, selected_core_build: &[] }
    }
}

fn is_zero(value: &u32) -> bool {
    *value == 0
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AugmentsRequest<'a> {
    #[serde(flatten)]
    pub context: &'a Context,
    pub slot_index: u32,
    pub offered_augments: &'a [String],
    pub top_item_pivots_k: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ResolveRequest<'a> {
    pub mode: GameMode,
    pub locale: &'a str,
    pub text: &'a str,
}
