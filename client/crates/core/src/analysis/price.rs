//! What an item still costs with the components in the bag.

use crate::api::LiveMapping;

/// The game's recipes are three levels deep; a catalog that says otherwise is wrong.
const DEEPEST_RECIPE: u8 = 4;

/// The gold left to pay for `item`: its price less the owned components, each used once. `None`
/// when the catalog does not price all of it.
pub(super) fn left_to_pay(item: &str, inventory: &[String], catalog: &LiveMapping) -> Option<u32> {
    let mut bag: Vec<&str> = inventory.iter().map(String::as_str).collect();
    Some(price(item, catalog)?.saturating_sub(owned_parts(item, &mut bag, catalog, DEEPEST_RECIPE)?))
}

fn price(item: &str, catalog: &LiveMapping) -> Option<u32> {
    catalog.item_prices.get(item).copied()
}

/// The price of what the bag already holds of an item's recipe.
fn owned_parts(item: &str, bag: &mut Vec<&str>, catalog: &LiveMapping, levels: u8) -> Option<u32> {
    let Some(levels) = levels.checked_sub(1) else { return Some(0) };
    let mut owned = 0;
    for part in catalog.item_components.get(item).into_iter().flatten() {
        let paid = match bag.iter().position(|held| held == part) {
            Some(at) => {
                bag.swap_remove(at);
                price(part, catalog)?
            }
            None => owned_parts(part, bag, catalog, levels)?,
        };
        owned = u32::saturating_add(owned, paid);
    }
    Some(owned)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn catalog() -> LiveMapping {
        serde_json::from_value(json!({
            "snapshot_id": "s", "champions": {}, "items": {}, "non_build_items": [],
            "item_prices": {"sword": 3000, "blade": 1300, "edge": 350, "axe": 900, "loop": 500},
            "item_components": {"sword": ["blade", "blade", "axe"], "blade": ["edge", "edge"], "loop": ["loop"]},
        }))
        .expect("a catalog")
    }

    #[test]
    fn an_owned_component_is_taken_off_the_price_once() {
        let catalog = catalog();
        let left =
            |held: &[&str]| left_to_pay("sword", &held.iter().map(|id| (*id).to_owned()).collect::<Vec<_>>(), &catalog);
        assert_eq!(left(&[]), Some(3000));
        assert_eq!(left(&["blade"]), Some(1700), "one of the two it takes");
        assert_eq!(left(&["edge", "edge", "edge", "axe"]), Some(1050), "parts of its parts");
        assert_eq!(left(&["blade", "blade", "axe", "axe", "edge"]), Some(0), "never below nothing");
    }

    #[test]
    fn a_catalog_that_does_not_make_sense_gives_no_price_and_ends() {
        let mut catalog = catalog();
        assert_eq!(left_to_pay("loop", &[], &catalog), Some(500), "built from itself");
        assert_eq!(left_to_pay("unknown", &[], &catalog), None);
        catalog.item_prices.remove("blade");
        assert_eq!(left_to_pay("sword", &["blade".to_owned()], &catalog), None, "a part without a price");
    }
}
