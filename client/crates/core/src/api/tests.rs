//! The contract with a backend older or newer than this client.

use serde_json::{Value, json};

use super::{AugmentsResponse, Health, ItemsResponse, LiveMapping, Rarity, Resolved};
use crate::{arena::Decision, testing::fixture};
use riemann_vision::FrameColor;

/// The answer recorded as `name`, to change before it is read.
fn recorded(name: &str) -> Value {
    let path = format!("{}/tests/fixtures/api/{name}.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).expect("recorded fixture")).expect("JSON")
}

/// Whether the client still reads the answer recorded as `name`, changed to `answer`.
fn reads(name: &str, answer: Value) -> bool {
    match name {
        "health" => serde_json::from_value::<Health>(answer).is_ok(),
        "live_mapping_aram_mayhem" => serde_json::from_value::<LiveMapping>(answer).is_ok(),
        "arena_preparation" => serde_json::from_value::<Decision>(answer).is_ok(),
        "augments" => serde_json::from_value::<AugmentsResponse>(answer).is_ok(),
        "resolve_augment_ambiguous" => serde_json::from_value::<Resolved>(answer).is_ok(),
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
        ("resolve_augment_ambiguous", "", "reason"),
        ("resolve_augment_ambiguous", "", "candidates"),
        ("resolve_augment_ambiguous", "/candidates/0", "confidence"),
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

/// The backend cannot tell two augments of one name apart by the text: it names both, as close to
/// the text as each other, and the client tells them apart by what else the card shows.
#[test]
fn a_text_the_backend_cannot_settle_names_the_augments_that_it_may_be() {
    let matches = |name: &str| {
        let ids = fixture::<Resolved>(name).into_matches().into_iter().map(|(id, _)| id);
        ids.collect::<Vec<_>>()
    };
    assert_eq!(matches("resolve_augment"), ["apex_inventor"]);
    assert_eq!(matches("resolve_augment_ambiguous"), ["double_strike", "dual_wield"], "read with a typo");
    assert!(matches("resolve_augment_unresolved").is_empty(), "close to nothing");

    let mut near: Value = fixture("resolve_augment_ambiguous");
    near["candidates"][1]["confidence"] = json!(0.9);
    let near: Resolved = serde_json::from_value(near).expect("matches the contract");
    assert!(near.into_matches().is_empty(), "nearly as close to two names is close to neither");
}

#[test]
fn the_rarities_are_read_as_the_backend_writes_them() {
    let mut answer = recorded("live_mapping_aram_mayhem");
    // The recording is from before the backend sent them.
    answer["augment_rarities"] =
        json!({"dual_wield": "prismatic", "double_strike": "silver", "goliath": "gold", "new": "mythic"});
    let mapping: LiveMapping = serde_json::from_value(answer).expect("matches the contract");
    let rarity = |id: &str| mapping.augment_rarities.get(id).copied();
    assert_eq!(rarity("new"), Some(Rarity::Other), "one the client does not know costs no other");
    let colors = ["dual_wield", "double_strike", "goliath", "new"].map(|id| mapping.augment_color(id));
    let expected = [Some(FrameColor::Prismatic), Some(FrameColor::Silver), Some(FrameColor::Gold), None];
    assert_eq!(colors, expected);
}

#[test]
fn the_shards_of_an_anvil_are_read_as_the_backend_writes_them() {
    // The recording of Mayhem is from before the backend sent them. It sends the ones of
    // Arena, whose recording has them: the game names the shards of both modes alike.
    let mut answer = recorded("live_mapping_aram_mayhem");
    answer["shard_names"] = recorded("live_mapping_arena")["shard_names"].clone();
    let mapping: LiveMapping = serde_json::from_value(answer).expect("matches the contract");
    assert_eq!(mapping.shard_names.len(), 40);
    for names in mapping.shard_names.values() {
        for (locale, name) in names {
            assert!(mapping.shard_titled(locale, name), "{name}");
            assert!(mapping.augments_titled(locale, name).is_empty(), "{name} is no augment of the mode");
        }
    }
    assert!(mapping.shard_titled("pt_br", "fragmento de dano de ataque"));
    assert!(!mapping.shard_titled("pt_br", "Ataque Duplo"));
    // Two shards whose names begin alike are both in the game, and both are shards.
    assert!(
        mapping.shard_titled("pt_br", "Fragmento de Vida")
            && mapping.shard_titled("pt_br", "Fragmento de Vida e Tamanho")
    );
    assert!(!mapping.shard_titled("pt_br", "Fragmento de"), "a title cut short names nothing");
}
