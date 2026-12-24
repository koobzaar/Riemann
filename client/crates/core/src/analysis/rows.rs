//! Item rows in the player's language, built from a catalog and backend recommendations.

use serde::Serialize;

use super::{price::left_to_pay, scored::Scored};
use crate::{
    api::{ItemRecommendation, LiveMapping},
    i18n::Locale,
    why::{Names, item_notes},
};

pub const TEAR_ID: &str = "tear_of_the_goddess";
/// Legendaries built from the Tear, as bought and once stacked (`adapters/cdragon.TEAR_UPGRADE_TO_BASE`).
const TEAR_ITEMS: [[&str; 2]; 4] = [
    ["manamune", "muramana"],
    ["archangel_s_staff", "seraph_s_embrace"],
    ["winter_s_approach", "fimbulwinter"],
    ["whispering_circlet", "diadem_of_songs"],
];

/// What the Tear of an item built from one is doing. The shop sells one at a time: the next waits
/// until the last has transformed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TearState {
    Buy,
    Stacking,
    Waiting,
}

/// The item as it was bought: a Tear item turns into another once it is stacked.
pub(super) fn bought_as(id: &str) -> &str {
    TEAR_ITEMS.iter().find(|[_, grown]| *grown == id).map_or(id, |[base, _]| base)
}

/// What the item turns into once its Tear is stacked.
pub(crate) fn grown_from(id: &str) -> &str {
    TEAR_ITEMS.iter().find(|[base, _]| *base == id).map_or(id, |[_, grown]| grown)
}

pub(super) fn held<'a>(mut owned: impl Iterator<Item = &'a str>, id: &str) -> bool {
    owned.any(|owned| owned == id || bought_as(owned) == id)
}

fn built_from_tear(id: &str) -> bool {
    TEAR_ITEMS.iter().any(|pair| pair.contains(&id))
}

/// The owned item whose Tear has not transformed yet.
pub(crate) fn stacking(inventory: &[String]) -> Option<&String> {
    inventory.iter().find(|id| TEAR_ITEMS.iter().any(|[base, _]| base == id))
}

/// Says of each item built from a Tear what that Tear is doing, for rows in buying order.
pub(super) fn follow_tears<'a>(rows: impl IntoIterator<Item = &'a mut ItemRow>, inventory: &[String]) {
    let in_the_bag = inventory.iter().any(|id| id == TEAR_ID);
    let mut taken = stacking(inventory).is_some();
    for row in rows.into_iter().filter(|row| row.tear.is_some()) {
        row.tear = if row.owned {
            (bought_as(&row.id) == row.id).then_some(TearState::Stacking)
        } else if std::mem::replace(&mut taken, true) {
            Some(TearState::Waiting)
        } else if in_the_bag {
            Some(TearState::Stacking)
        } else {
            Some(TearState::Buy)
        };
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ItemRow {
    pub id: String,
    pub name: String,
    pub icon: Option<String>,
    pub owned: bool,
    /// For an item built from a Tear that has not transformed, where the mode sells the Tear.
    pub tear: Option<TearState>,
    /// The gold left to pay with the components in the bag. `None`: the price is not known.
    pub cost: Option<u32>,
    /// Only a variant of the core, not a step of it.
    pub variant_only: bool,
    /// The chosen augment that lifts this item most.
    pub augment: Option<String>,
    /// That augment asks for the item, however it ranks.
    pub required: bool,
    pub reason: String,
    pub scored: Option<Scored>,
    /// Ranked first, but the data cannot tell it from this one.
    pub tied_with: Option<String>,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct RowMaker<'a> {
    pub(super) mapping: &'a LiveMapping,
    pub(super) locale: Locale,
    /// The canonical items in the bag, components included.
    inventory: &'a [String],
    sells_tear: bool,
}

impl<'a> RowMaker<'a> {
    pub(super) fn new(mapping: &'a LiveMapping, locale: Locale, inventory: &'a [String]) -> Self {
        Self { mapping, locale, inventory, sells_tear: mapping.item_names.contains_key(TEAR_ID) }
    }

    pub(super) fn names(&self) -> Names<'a> {
        Names { mapping: self.mapping, locale: self.locale }
    }

    pub(super) fn item(&self, id: &str) -> ItemRow {
        self.named(id, self.mapping.item_name(id, self.locale.backend()))
    }

    fn named(&self, id: &str, name: String) -> ItemRow {
        ItemRow {
            id: id.to_owned(),
            name,
            icon: self.mapping.icon(id).map(str::to_owned),
            owned: false,
            tear: (self.sells_tear && built_from_tear(id)).then_some(TearState::Buy),
            cost: left_to_pay(id, self.inventory, self.mapping),
            variant_only: false,
            augment: None,
            required: false,
            reason: String::new(),
            scored: None,
            tied_with: None,
        }
    }

    pub(super) fn owned(&self, id: &str) -> ItemRow {
        ItemRow { owned: true, ..self.item(id) }
    }

    /// The backend's name for the item, else the catalog's.
    fn name(&self, rec: &ItemRecommendation) -> String {
        if rec.display_name.is_empty() {
            self.mapping.item_name(&rec.item_id, self.locale.backend())
        } else {
            rec.display_name.clone()
        }
    }

    /// One row per recommendation, in the backend's order.
    pub(super) fn ranked(&self, recs: &[ItemRecommendation]) -> Vec<ItemRow> {
        recs.iter()
            .enumerate()
            .map(|(index, rec)| {
                let next = recs.get(index + 1);
                let row = self.named(&rec.item_id, self.name(rec));
                ItemRow {
                    augment: rec.augment_id.clone().filter(|augment| !augment.is_empty()),
                    required: rec.required_by_augment,
                    scored: Scored::of(
                        &rec.score,
                        next.map(|next| (self.name(next), &next.score)),
                        item_notes(rec, &self.names()),
                        self.locale,
                    ),
                    tied_with: next
                        .filter(|next| index == 0 && rec.score.ties_with(&next.score))
                        .map(|next| self.name(next)),
                    ..row
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::{api::ItemsResponse, testing::fixture};

    #[test]
    fn a_second_tear_waits_until_the_first_transforms() {
        let mapping: LiveMapping = fixture("live_mapping_aram_mayhem");
        let states = |inventory: &[&str], path: &[(&str, bool)]| -> Vec<Option<TearState>> {
            let inventory: Vec<String> = inventory.iter().map(|id| (*id).to_owned()).collect();
            let maker = RowMaker::new(&mapping, Locale::get("en_us"), &inventory);
            let mut rows: Vec<ItemRow> =
                path.iter().map(|(id, owned)| ItemRow { owned: *owned, ..maker.item(id) }).collect();
            follow_tears(&mut rows, &inventory);
            rows.into_iter().map(|row| row.tear).collect()
        };
        use TearState::{Buy, Stacking, Waiting};
        let plan = [("rod_of_ages", false), ("archangel_s_staff", false), ("winter_s_approach", false)];
        assert_eq!(states(&[], &plan), [None, Some(Buy), Some(Waiting)]);
        assert_eq!(states(&[TEAR_ID], &plan), [None, Some(Stacking), Some(Waiting)]);
        let bought = [("archangel_s_staff", true), ("winter_s_approach", false)];
        assert_eq!(states(&["archangel_s_staff"], &bought), [Some(Stacking), Some(Waiting)]);
        let grown = [("seraph_s_embrace", true), ("winter_s_approach", false)];
        assert_eq!(states(&["seraph_s_embrace"], &grown), [None, Some(Buy)], "the shop sells another now");
        assert_eq!(states(&["seraph_s_embrace", TEAR_ID], &grown), [None, Some(Stacking)]);
    }

    #[test]
    fn a_number_nobody_can_back_is_not_shown() {
        let mapping: LiveMapping = fixture("live_mapping_aram_mayhem");
        let mut recorded: serde_json::Value = fixture("items_opening");
        let set = |rec: &mut serde_json::Value, games: f64, effects: f64, score: f64| {
            rec["effective_sample_size"] = json!(games);
            rec["mechanistic_delta_logit"] = json!(effects);
            rec["composite_score"] = json!(score);
        };
        set(&mut recorded["recommendations"][0], 0.0, 0.0, -0.4);
        set(&mut recorded["recommendations"][1], 0.0, 0.2, 0.2);
        let response: ItemsResponse = serde_json::from_value(recorded).expect("still the contract");
        let rows = RowMaker::new(&mapping, Locale::get("pt_br"), &[]).ranked(&response.recommendations);
        assert_eq!(rows[0].scored, None, "the floor of a slot nobody bought it in");
        let by_effects = rows[1].scored.as_ref().expect("its effects back it");
        assert_eq!((&by_effects.games, by_effects.range), (&None, None));
    }
}
