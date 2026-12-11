//! Item rows in the player's language, built from a catalog and backend recommendations.

use serde::Serialize;

use crate::{
    api::{EntityKind, ItemRecommendation, ItemsResponse, LiveMapping},
    i18n::{Locale, Sign},
    why::{Names, WhySection, item_ledger, percent},
};

pub const TEAR_ID: &str = "tear_of_the_goddess";
/// Legendaries built from the Tear, base and transformed (`adapters/cdragon.TEAR_UPGRADE_TO_BASE`).
const TEAR_ITEMS: [&str; 8] = [
    "manamune",
    "muramana",
    "archangel_s_staff",
    "seraph_s_embrace",
    "winter_s_approach",
    "fimbulwinter",
    "whispering_circlet",
    "diadem_of_songs",
];

pub(super) fn built_from_tear(id: &str) -> bool {
    TEAR_ITEMS.contains(&id)
}

/// The hover card of a tile: every term of its score.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Ledger {
    pub score: String,
    pub sections: Vec<WhySection>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ItemRow {
    pub id: String,
    pub name: String,
    pub icon: Option<String>,
    pub owned: bool,
    /// Shown beside a Tear-built item when the mode sells the Tear.
    pub tear: bool,
    /// Ranked first, but within the bias of the runner-up.
    pub close_call: bool,
    /// Only a variant of the core, not a step of it.
    pub variant_only: bool,
    /// The chosen augment that lifts this item most.
    pub augment: Option<String>,
    pub required: bool,
    pub reason: String,
    pub stats: Option<Stats>,
    pub ledger: Option<Ledger>,
    pub tie_with: Option<Box<ItemRow>>,
}

/// A win-rate delta and its sample, as the panel shows them.
#[derive(Debug, Clone, PartialEq)]
pub struct Stats {
    pub delta: f64,
    /// `+2,1`
    pub value: String,
    /// `+2,1 pp`
    pub points: String,
    /// `1.344 jogos`
    pub games: String,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct RowMaker<'a> {
    pub(super) mapping: &'a LiveMapping,
    pub(super) locale: Locale,
    sells_tear: bool,
}

impl<'a> RowMaker<'a> {
    pub(super) fn new(mapping: &'a LiveMapping, locale: Locale) -> Self {
        Self { mapping, locale, sells_tear: mapping.item_names.contains_key(TEAR_ID) }
    }

    pub(super) fn names(&self) -> Names<'a> {
        Names { mapping: self.mapping, locale: self.locale }
    }

    pub(super) fn sells_tear(&self) -> bool {
        self.sells_tear
    }

    pub(super) fn item(&self, id: &str) -> ItemRow {
        self.named(id, self.mapping.item_name(id, self.locale.backend()))
    }

    /// The backend's name for the item, else the catalog's.
    fn item_named(&self, id: &str, name: &str) -> ItemRow {
        if name.is_empty() { self.item(id) } else { self.named(id, name.to_owned()) }
    }

    fn named(&self, id: &str, name: String) -> ItemRow {
        ItemRow {
            id: id.to_owned(),
            name,
            icon: self.mapping.icon(id).map(str::to_owned),
            owned: false,
            tear: self.sells_tear && built_from_tear(id),
            close_call: false,
            variant_only: false,
            augment: None,
            required: false,
            reason: String::new(),
            stats: None,
            ledger: None,
            tie_with: None,
        }
    }

    pub(super) fn owned(&self, id: &str) -> ItemRow {
        ItemRow { owned: true, ..self.item(id) }
    }

    pub(super) fn ranked_response(&self, response: &ItemsResponse) -> Vec<ItemRow> {
        let recs: Vec<&ItemRecommendation> = response.recommendations.iter().collect();
        self.ranked(&recs, response.inferred_slot_index)
    }

    /// One row per recommendation, ranked in the order given, each with its ledger; the first
    /// names its runner-up when the two are a close call.
    pub(super) fn ranked(&self, recs: &[&ItemRecommendation], inferred_slot_index: Option<u32>) -> Vec<ItemRow> {
        recs.iter()
            .enumerate()
            .map(|(index, rec)| {
                let other = if index == 0 { recs.get(1) } else { recs.first() }.copied();
                let close_call = index == 0 && rec.score.is_bias_robust_on_means == Some(false);
                let tie_with = other
                    .filter(|_| close_call)
                    .map(|o| Box::new(self.with_stats(self.item_named(&o.item_id, &o.display_name), o)));
                let ledger = Ledger {
                    score: match rec.score.power_score {
                        Some(power) => percent(self.locale, power, Sign::Always),
                        None => self.locale.number(rec.score.composite_score, 2, Sign::Negative),
                    },
                    sections: item_ledger(rec, other, index + 1, inferred_slot_index, self.locale, &self.names()),
                };
                ItemRow {
                    close_call,
                    augment: rec
                        .augment_id
                        .as_deref()
                        .filter(|a| !a.is_empty())
                        .map(|a| self.names().of(a, EntityKind::Augment).0),
                    required: rec.required_by_augment,
                    ledger: Some(ledger),
                    tie_with,
                    ..self.with_stats(self.item_named(&rec.item_id, &rec.display_name), rec)
                }
            })
            .collect()
    }

    fn with_stats(&self, row: ItemRow, rec: &ItemRecommendation) -> ItemRow {
        let (delta, sample) = (rec.score.standardized_wr_delta, rec.score.effective_sample_size);
        let stats = Stats {
            delta,
            value: self.locale.number(delta * 100.0, 1, Sign::Always),
            points: self.locale.points(delta),
            games: self.locale.games(sample),
        };
        ItemRow { stats: Some(stats), ..row }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::testing::fixture;

    #[test]
    fn an_item_a_chosen_augment_asks_for_names_that_augment() {
        let mapping: LiveMapping = fixture("live_mapping_aram_mayhem");
        let mut recorded: serde_json::Value = fixture("items_opening");
        recorded["recommendations"][0]["augment_id"] = json!("weapon_of_destiny");
        recorded["recommendations"][0]["required_by_augment"] = json!(true);
        recorded["recommendations"][1]["augment_id"] = json!("");
        let response: ItemsResponse = serde_json::from_value(recorded).expect("still the contract");
        let rows = RowMaker::new(&mapping, Locale::get("pt_br")).ranked_response(&response);
        let shown: Vec<(Option<&str>, bool)> =
            rows.iter().take(3).map(|r| (r.augment.as_deref(), r.required)).collect();
        assert_eq!(shown, [(Some("Arma do Destino"), true), (None, false), (Some("Inventor Apex"), false)]);
    }
}
