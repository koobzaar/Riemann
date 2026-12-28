//! What an item costs, and how much of it the components in the bag already paid.

use crate::api::LiveMapping;

/// The game's recipes are three levels deep; a catalog that says otherwise is wrong.
const DEEPEST_RECIPE: u8 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Price {
    whole: u32,
    /// The part of it that the owned components are worth.
    paid: u32,
}

impl Price {
    /// Of something that takes no components.
    pub fn plain(whole: u32) -> Self {
        Self { whole, paid: 0 }
    }

    /// Of `item` at `whole`, with each component in `bag` (item numbers) used once. `None` when
    /// the catalog does not price one of them.
    pub fn of(item: &str, whole: u32, bag: &[u32], catalog: &LiveMapping) -> Option<Self> {
        let mut bag: Vec<&str> =
            bag.iter().filter_map(|number| catalog.items.get(number)).map(String::as_str).collect();
        Some(Self { whole, paid: owned_parts(item, &mut bag, catalog, DEEPEST_RECIPE)?.min(whole) })
    }

    pub fn left(self) -> u32 {
        self.whole - self.paid
    }

    /// The share of the whole price held in components and gold, in percent. Against what is left
    /// to pay instead, buying a component would empty it.
    pub fn held(self, gold: u32) -> u32 {
        let held = u64::from(self.paid) + u64::from(gold);
        let percent = (held * 100).checked_div(u64::from(self.whole)).unwrap_or(100).min(100);
        u32::try_from(percent).unwrap_or(100)
    }
}

/// The price of what the bag already holds of an item's recipe.
fn owned_parts(item: &str, bag: &mut Vec<&str>, catalog: &LiveMapping, levels: u8) -> Option<u32> {
    let Some(levels) = levels.checked_sub(1) else { return Some(0) };
    let mut owned = 0;
    for part in catalog.item_components.get(item).into_iter().flatten() {
        let paid = match bag.iter().position(|held| held == part) {
            Some(at) => {
                bag.swap_remove(at);
                catalog.item_prices.get(part).copied()?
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

    const BLADE: u32 = 1;
    const EDGE: u32 = 2;
    const AXE: u32 = 3;

    fn catalog() -> LiveMapping {
        serde_json::from_value(json!({
            "snapshot_id": "s", "champions": {}, "non_build_items": [],
            "items": {"1": "blade", "2": "edge", "3": "axe"},
            "item_prices": {"sword": 3000, "blade": 1300, "edge": 350, "axe": 900, "loop": 500},
            "item_components": {"sword": ["blade", "blade", "axe"], "blade": ["edge", "edge"], "loop": ["loop"]},
        }))
        .expect("a catalog")
    }

    #[test]
    fn an_owned_component_is_taken_off_the_price_once() {
        let catalog = catalog();
        let left = |bag: &[u32]| Price::of("sword", 3000, bag, &catalog).map(Price::left);
        assert_eq!(left(&[]), Some(3000));
        assert_eq!(left(&[BLADE]), Some(1700), "one of the two it takes");
        assert_eq!(left(&[EDGE, EDGE, EDGE, AXE]), Some(1050), "parts of its parts");
        assert_eq!(left(&[BLADE, BLADE, AXE, AXE, EDGE]), Some(0), "never below nothing");
    }

    #[test]
    fn a_catalog_that_does_not_make_sense_gives_no_price_and_ends() {
        let mut catalog = catalog();
        assert_eq!(Price::of("loop", 500, &[], &catalog), Some(Price::plain(500)), "built from itself");
        catalog.item_prices.remove("blade");
        assert_eq!(Price::of("sword", 3000, &[BLADE], &catalog), None, "a part without a price");
    }
}
