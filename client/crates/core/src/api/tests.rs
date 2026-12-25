//! The contract with a backend older or newer than this client.

use serde_json::{Value, json};

use super::{AugmentsResponse, Health, ItemsResponse, LiveMapping};
use crate::{arena::Decision, testing::fixture};

/// Whether the client still reads the answer recorded as `name`, changed to `answer`.
fn reads(name: &str, answer: Value) -> bool {
    match name {
        "health" => serde_json::from_value::<Health>(answer).is_ok(),
        "live_mapping_aram_mayhem" => serde_json::from_value::<LiveMapping>(answer).is_ok(),
        "arena_preparation" => serde_json::from_value::<Decision>(answer).is_ok(),
        "augments" => serde_json::from_value::<AugmentsResponse>(answer).is_ok(),
        _ => serde_json::from_value::<ItemsResponse>(answer).is_ok(),
    }
}

#[test]
fn a_detail_missing_or_in_another_shape_never_costs_the_whole_answer() {
    let details = [
        ("health", "", "catalog_patch"),
        ("live_mapping_aram_mayhem", "", "item_prices"),
        ("live_mapping_aram_mayhem", "", "item_components"),
        ("arena_preparation", "/threat", "true"),
        ("arena_preparation", "/threat", "sustain"),
        ("arena_preparation", "/threat", "anti_heal"),
        ("items_opening", "/core_builds/0", "games"),
        ("items_post_core", "/recommendations/0/physical_metrics", "converted_overflow_stats"),
        ("items_post_core", "/recommendations/0/physical_metrics", "base_cooldown_s"),
        ("items_post_core", "/defense/enemies/0", "champion_id"),
        ("items_post_core", "/defense/enemies/0", "damage_type"),
        ("items_post_core", "/sell_suggestions/0", "replacement_score"),
        ("augments", "/recommendations/0", "physical_metrics"),
        ("augments", "/recommendations/0/top_item_pivots/0", "composite_score"),
        ("augments", "/recommendations/0/trio_matches/0", "missing_augment_ids"),
        ("augments", "/recommendations/0/trio_matches/0", "shrunk_excess_logit"),
    ];
    for (name, holder, field) in details {
        let mut recorded: Value = fixture(name);
        match name {
            "items_post_core" => {
                recorded["sell_suggestions"] = json!([{
                    "sell_item_id": "rod_of_ages", "buy_item_id": "riftmaker", "trigger": "full_build_upgrade",
                    "score_gain": 0.1, "net_gold_cost": 1000,
                }]);
            }
            "augments" => {
                recorded["recommendations"][0]["trio_matches"] =
                    json!([{ "partner_augment_ids": ["goliath"], "games": 100, "win_rate": 0.6 }]);
            }
            _ => {}
        }
        for shape in
            [None, Some(Value::Null), Some(json!("?")), Some(json!(-1.5)), Some(json!([true])), Some(json!({}))]
        {
            let mut answer = recorded.clone();
            let held = answer.pointer_mut(holder).and_then(Value::as_object_mut).expect("recorded with this part");
            match shape.clone() {
                Some(value) => held.insert(field.to_owned(), value),
                None => held.remove(field),
            };
            assert!(reads(name, answer), "{name}{holder}/{field} as {shape:?}");
        }
    }
}

#[test]
fn a_huge_number_breaks_the_answer_only_where_the_client_needs_it() {
    let reads = |answer: Value| super::responses::read::<super::AugmentsResponse>(answer).is_ok();
    let mut answer: Value = fixture("augments");
    answer["generated_at"] = json!(1_797_903_190_123_u64);
    answer["recommendations"][0]["new_counts"] = json!([1e12, { "at": 1e12 }]);
    assert!(reads(answer.clone()), "fields of a newer backend");
    answer["recommendations"][0]["composite_score"] = json!(1e12);
    assert!(!reads(answer), "the score itself");
}
