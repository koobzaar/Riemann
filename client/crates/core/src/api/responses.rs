//! Responses, keeping only the fields the client reads.

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize, de::DeserializeOwned};
use serde_json::Value;

use crate::source::SourceError;

/// Reads an answer. A number past any count, price or estimate counts as absent: where the client
/// needs it the answer is broken, and in a field only newer clients read it harms nobody.
pub fn read<T: DeserializeOwned>(mut answer: Value) -> Result<T, SourceError> {
    const LARGEST: f64 = 1e9;
    fn broken(value: &Value) -> bool {
        matches!(value, Value::Number(number) if number.as_f64().is_none_or(|number| number.abs() > LARGEST))
    }
    fn drop_broken(value: &mut Value) {
        match value {
            Value::Array(values) => {
                for value in values {
                    if broken(value) {
                        *value = Value::Null;
                    } else {
                        drop_broken(value);
                    }
                }
            }
            Value::Object(fields) => {
                fields.retain(|_, value| !broken(value));
                fields.values_mut().for_each(drop_broken);
            }
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
        }
    }
    drop_broken(&mut answer);
    serde_json::from_value(answer).map_err(|error| SourceError::Invalid(error.to_string()))
}

/// For a field the client can do without: one it cannot read counts as absent, so a change in it
/// never costs the whole answer.
pub(crate) fn lenient<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned + Default,
{
    let value = Value::deserialize(deserializer)?;
    Ok(T::deserialize(value).unwrap_or_default())
}

#[derive(Debug, Clone, Deserialize)]
pub struct Resolved {
    pub snapshot_id: Option<String>,
    pub resolved: bool,
    pub canonical_id: Option<String>,
    pub display_name: Option<String>,
    /// Why, as the backend words it.
    #[serde(default, deserialize_with = "lenient")]
    pub reason: String,
    /// The names closest to the text, the closest first. An older backend sends none.
    #[serde(default, deserialize_with = "lenient")]
    pub candidates: Vec<Candidate>,
}

/// A name close to a text, and how close.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Candidate {
    pub canonical_id: String,
    pub display_name: String,
    pub confidence: f64,
}

impl Resolved {
    /// Every `(canonical id, display name)` the text may be: the one it matched, or, when the
    /// backend could not tell which, the ones exactly as close to it as each other. Two augments
    /// of one name are so to any reading of it; what else the card shows tells them apart. A text
    /// only nearly as close to two names is close to neither.
    pub fn into_matches(self) -> Vec<(String, String)> {
        let named = |id: &str, name: &str| !id.is_empty() && !name.is_empty();
        if self.resolved {
            let one = self.canonical_id.zip(self.display_name).filter(|(id, name)| named(id, name));
            return one.into_iter().collect();
        }
        let closest = self.candidates.first().map_or(0.0, |first| first.confidence);
        let tied: Vec<_> = (self.candidates.into_iter())
            .take_while(|candidate| (candidate.confidence - closest).abs() < 1e-9)
            .filter(|candidate| named(&candidate.canonical_id, &candidate.display_name))
            .map(|candidate| (candidate.canonical_id, candidate.display_name))
            .collect();
        if self.reason == "ambiguous_match" && tied.len() > 1 { tied } else { Vec::new() }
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
    pub mechanistic_delta_logit: f64,
    pub sensitivity_envelope_logit: (f64, f64),
    #[serde(default)]
    pub win_probability_over_next: Option<f64>,
    #[serde(default)]
    pub is_popular_trap: bool,
    pub effective_sample_size: f64,
    pub corroboration: Corroboration,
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

/// What a logit adds to the win rate of an even match, as a share of games.
pub fn gain_of(logit: f64) -> f64 {
    1.0 / (1.0 + (-logit).exp()) - 0.5
}

impl Score {
    /// The win rate this pick adds, everything counted.
    pub fn gain(&self) -> f64 {
        gain_of(self.composite_score)
    }

    /// Whether the data hardly tells this pick from `next`, the one right after it in the backend's
    /// order. The backend's own bounds on bias would call almost every pair a tie.
    pub fn ties_with(&self, next: &Self) -> bool {
        /// Under this chance of being better, either will do.
        const SURE: f64 = 0.6;
        /// Two estimates from different counts have no such chance: half a point of win rate.
        const CLOSE: f64 = 0.005;
        match self.win_probability_over_next {
            Some(chance) => chance < SURE,
            None => self.gain() - next.gain() < CLOSE,
        }
    }

    /// Where 90% of the estimates of [`Self::gain`] fall. `None` without games behind them.
    pub fn gain_range(&self) -> Option<(f64, f64)> {
        let (low, high) = self.association_ci_90_logit;
        (self.effective_sample_size > 0.0 && low < high)
            .then(|| (gain_of(low + self.mechanistic_delta_logit), gain_of(high + self.mechanistic_delta_logit)))
    }
}

#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
pub struct ItemMetrics {
    #[serde(default, deserialize_with = "lenient")]
    pub base_cooldown_s: Option<f64>,
    #[serde(default)]
    pub effective_cooldown_s: Option<f64>,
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

/// Where the games of an item were seen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Evidence {
    /// At this point of the build.
    Slot,
    /// At any point of it.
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
    pub value_health: f64,
    pub value_armor: f64,
    pub value_mr: f64,
    pub physical_share: f64,
    pub effective_armor: f64,
    pub effective_mr: f64,
    #[serde(default)]
    pub enemies: Vec<DefenseEnemy>,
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
    pub buy_item_id: String,
    pub trigger: SwapTrigger,
    /// What the bought item is worth in place of the sold one.
    #[serde(default, deserialize_with = "lenient")]
    pub replacement_score: Option<f64>,
    pub score_gain: f64,
    pub net_gold_cost: u32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ItemsResponse {
    pub snapshot_id: String,
    #[serde(default)]
    pub warnings: Vec<String>,
    pub recommendations: Vec<ItemRecommendation>,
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
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ItemPivot {
    pub item_id: String,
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
    pub champion_rank: Option<u32>,
    #[serde(default)]
    pub champion_rank_total: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct AugmentsResponse {
    pub snapshot_id: String,
    #[serde(default)]
    pub unresolved_inputs: Vec<Value>,
    pub recommendations: Vec<AugmentRecommendation>,
}
