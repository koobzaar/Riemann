//! Responses, keeping only the fields the client reads.

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize, de::DeserializeOwned};

/// For a field the client can do without: one it cannot read counts as absent, so a change in it
/// never costs the whole answer.
pub(crate) fn lenient<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned + Default,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(T::deserialize(value).unwrap_or_default())
}

#[derive(Debug, Clone, Deserialize)]
pub struct Resolved {
    pub snapshot_id: Option<String>,
    pub resolved: bool,
    pub canonical_id: Option<String>,
    pub display_name: Option<String>,
}

impl Resolved {
    /// `(canonical id, display name)` when the text matched.
    pub fn into_match(self) -> Option<(String, String)> {
        match (self.resolved, self.canonical_id, self.display_name) {
            (true, Some(id), Some(name)) if !id.is_empty() && !name.is_empty() => Some((id, name)),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Reason {
    pub code: String,
    pub message: String,
    pub delta_logit: f64,
    #[serde(default)]
    pub related_id: Option<String>,
    #[serde(default)]
    pub related_kind: Option<EntityKind>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PowerReason {
    pub code: String,
    pub delta_power: f64,
    #[serde(default)]
    pub related_id: Option<String>,
    #[serde(default)]
    pub related_kind: Option<EntityKind>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityKind {
    Augment,
    #[serde(other)]
    Item,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Corroboration {
    #[serde(default)]
    pub secondary_sources_checked: u32,
    #[serde(default)]
    pub max_source_disagreement_logit: Option<f64>,
    #[serde(default)]
    pub status: CorroborationStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CorroborationStatus {
    Aligned,
    Divergent,
    #[default]
    #[serde(other)]
    NoSecondary,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Score {
    pub composite_score: f64,
    pub association_mean_logit: f64,
    pub association_ci_90_logit: (f64, f64),
    pub standardized_wr_delta: f64,
    pub mechanistic_delta_logit: f64,
    pub bias_sensitivity_bound: f64,
    pub sensitivity_envelope_logit: (f64, f64),
    #[serde(default)]
    pub is_bias_robust_on_means: Option<bool>,
    #[serde(default)]
    pub is_envelope_separated: Option<bool>,
    #[serde(default)]
    pub win_probability_over_next: Option<f64>,
    #[serde(default)]
    pub is_popular_trap: bool,
    pub effective_sample_size: f64,
    pub corroboration: Corroboration,
    pub prior_mean_logit: f64,
    #[serde(default)]
    pub reasons: Vec<Reason>,
    /// The power scale: damage dealt before dying this pick adds, as a share of the champion
    /// alone. Absent under the legacy engine.
    #[serde(default)]
    pub power_score: Option<f64>,
    #[serde(default)]
    pub power_complete: Option<bool>,
    #[serde(default)]
    pub power_reasons: Vec<PowerReason>,
}

#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
pub struct ItemMetrics {
    #[serde(default, deserialize_with = "lenient")]
    pub base_cooldown_s: Option<f64>,
    #[serde(default)]
    pub effective_cooldown_s: Option<f64>,
    #[serde(default)]
    pub usable_crit_added: f64,
    #[serde(default)]
    pub wasted_crit_added: f64,
    /// What crit chance above 100% turns into: `adaptive_force`, `bonus_ad_per_crit`, ...
    #[serde(default, deserialize_with = "lenient")]
    pub converted_overflow_stats: BTreeMap<String, f64>,
    #[serde(default)]
    pub weapon_of_destiny_bound_item: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
pub struct AugmentMetrics {
    #[serde(default, deserialize_with = "lenient")]
    pub usable_crit_added: f64,
    #[serde(default, deserialize_with = "lenient")]
    pub converted_overflow_stats: BTreeMap<String, f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Evidence {
    Slot,
    AllFallback,
    Pivot,
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ItemRecommendation {
    pub item_id: String,
    pub display_name: String,
    #[serde(default)]
    pub evidence: Option<Evidence>,
    #[serde(default)]
    pub pivot_reason_code: Option<String>,
    #[serde(flatten)]
    pub score: Score,
    pub physical_metrics: ItemMetrics,
    #[serde(default)]
    pub augment_id: Option<String>,
    #[serde(default)]
    pub required_by_augment: bool,
    #[serde(default)]
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PlannedStep {
    #[serde(default)]
    pub evidence: Option<Evidence>,
    pub slot_index: u32,
    pub item_id: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct CoreBuildOption {
    pub item_ids: Vec<String>,
    #[serde(default)]
    pub starter_item_ids: Vec<String>,
    /// Zero for a build Riemann put together and nobody was seen playing.
    #[serde(default, deserialize_with = "lenient")]
    pub games: u32,
    #[serde(default)]
    pub fits_chosen_augments: bool,
    #[serde(default)]
    pub source: BuildSource,
    #[serde(default)]
    pub total_score: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BuildSource {
    Riemann,
    #[default]
    #[serde(other)]
    Popular,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuildFilter {
    None,
    Matched,
    NoMatch,
    #[default]
    #[serde(other)]
    Unavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchupReason {
    Marksmen,
    CrowdControl,
    MagicDamage,
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct MatchupBoot {
    pub item_id: String,
    pub reason_code: MatchupReason,
    pub count: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Defense {
    Armor,
    MagicResist,
    Health,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DamageType {
    Physical,
    Magic,
    Mixed,
    #[default]
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DefenseEnemy {
    #[serde(default, deserialize_with = "lenient")]
    pub champion_id: String,
    pub display_name: String,
    #[serde(default, deserialize_with = "lenient")]
    pub damage_type: DamageType,
    #[serde(default)]
    pub armor_pen_pct: f64,
    #[serde(default)]
    pub lethality: f64,
    #[serde(default)]
    pub magic_pen_pct: f64,
    #[serde(default)]
    pub magic_pen_flat: f64,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DefenseMatchup {
    /// `None` for a verdict this client does not know: no line is highlighted.
    #[serde(deserialize_with = "lenient")]
    pub verdict: Option<Defense>,
    pub value_health: f64,
    pub value_armor: f64,
    pub value_mr: f64,
    pub physical_share: f64,
    pub effective_armor: f64,
    pub effective_mr: f64,
    #[serde(default)]
    pub enemies: Vec<DefenseEnemy>,
}

impl DefenseMatchup {
    pub fn value(&self, kind: Defense) -> f64 {
        match kind {
            Defense::Armor => self.value_armor,
            Defense::MagicResist => self.value_mr,
            Defense::Health => self.value_health,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SwapTrigger {
    AntiSynergy,
    FreeSlot,
    EarlySpike,
    FullBuildUpgrade,
    #[serde(other)]
    ContextShift,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SellSuggestion {
    pub sell_item_id: String,
    pub sell_display_name: String,
    pub buy_item_id: String,
    pub buy_display_name: String,
    pub trigger: SwapTrigger,
    pub reason_message: String,
    /// What the sold item is worth where it is, in the same logits as the bought one's score.
    #[serde(default, deserialize_with = "lenient")]
    pub current_item_score: Option<f64>,
    pub score_gain: f64,
    pub net_gold_cost: u32,
    #[serde(default)]
    pub affordable_now: bool,
    #[serde(default)]
    pub is_boot_swap: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ItemsResponse {
    pub snapshot_id: String,
    #[serde(default)]
    pub warnings: Vec<String>,
    pub recommendations: Vec<ItemRecommendation>,
    #[serde(default)]
    pub inferred_slot_index: Option<u32>,
    #[serde(default)]
    pub core_leader_item_id: Option<String>,
    #[serde(default)]
    pub planned_path: Vec<PlannedStep>,
    #[serde(default)]
    pub core_builds: Vec<CoreBuildOption>,
    #[serde(default)]
    pub riemann_build: Option<CoreBuildOption>,
    #[serde(default)]
    pub build_filter: BuildFilter,
    #[serde(default)]
    pub selected_core_build_active: Option<bool>,
    /// Items of the picked build that the shop refuses beside the ones owned.
    #[serde(default)]
    pub refused_core_items: Vec<String>,
    #[serde(default)]
    pub matchup_boot: Option<MatchupBoot>,
    #[serde(default)]
    pub defense: Option<DefenseMatchup>,
    #[serde(default)]
    pub sell_suggestions: Vec<SellSuggestion>,
    #[serde(default)]
    pub scoring_mode: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ItemPivot {
    pub item_id: String,
    pub display_name: String,
    #[serde(default, deserialize_with = "lenient")]
    pub composite_score: Option<f64>,
    #[serde(default)]
    pub reason_codes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct TrioMatch {
    pub partner_augment_ids: Vec<String>,
    #[serde(default, deserialize_with = "lenient")]
    pub missing_augment_ids: Vec<String>,
    #[serde(default)]
    pub completed: bool,
    pub games: u32,
    pub win_rate: f64,
    #[serde(default, deserialize_with = "lenient")]
    pub shrunk_excess_logit: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct AugmentRecommendation {
    pub canonical_id: String,
    pub display_name: String,
    #[serde(flatten)]
    pub score: Score,
    #[serde(default, deserialize_with = "lenient")]
    pub physical_metrics: AugmentMetrics,
    #[serde(default)]
    pub top_item_pivots: Vec<ItemPivot>,
    #[serde(default)]
    pub trio_matches: Vec<TrioMatch>,
    #[serde(default)]
    pub curated_tier: Option<i32>,
    #[serde(default)]
    pub champion_rank: Option<u32>,
    #[serde(default)]
    pub champion_rank_total: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct AugmentsResponse {
    pub snapshot_id: String,
    #[serde(default)]
    pub unresolved_inputs: Vec<serde_json::Value>,
    pub recommendations: Vec<AugmentRecommendation>,
    #[serde(default)]
    pub scoring_mode: Option<String>,
}

/// The backend returns both scales and orders by one; the power numbers are shown only when
/// they are the order, so a list ranked by win rate never reads as a power ranking.
fn keep_ranked_scale<'a>(scoring_mode: Option<&str>, scores: impl Iterator<Item = &'a mut Score>) {
    if scoring_mode != Some("power") {
        for score in scores {
            score.power_score = None;
            score.power_complete = None;
            score.power_reasons.clear();
        }
    }
}

impl ItemsResponse {
    pub fn on_ranked_scale(mut self) -> Self {
        keep_ranked_scale(self.scoring_mode.as_deref(), self.recommendations.iter_mut().map(|r| &mut r.score));
        self
    }
}

impl AugmentsResponse {
    pub fn on_ranked_scale(mut self) -> Self {
        keep_ranked_scale(self.scoring_mode.as_deref(), self.recommendations.iter_mut().map(|r| &mut r.score));
        self
    }
}
