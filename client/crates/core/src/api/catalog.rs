//! The live-mapping catalog: Live Client numbers and aliases to canonical ids, names, icons.

use std::{collections::HashMap, sync::OnceLock};

use serde::{Deserialize, Serialize};

use super::{LocalizedNames, lenient, titles::TitleIndex};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemClass {
    Starter,
    Component,
    Boots,
    Consumable,
    ShopLegendary,
    TransformedLegendary,
    #[serde(other)]
    Other,
}

impl ItemClass {
    pub fn is_legendary(self) -> bool {
        matches!(self, Self::ShopLegendary | Self::TransformedLegendary)
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct LiveMapping {
    pub snapshot_id: String,
    /// Live Client champion alias (lowercase) to canonical champion id.
    pub champions: HashMap<String, String>,
    #[serde(default)]
    pub champion_names: HashMap<String, String>,
    /// Live Client item number to canonical item id.
    pub items: HashMap<u32, String>,
    pub non_build_items: Vec<u32>,
    #[serde(default)]
    pub item_icons: HashMap<String, String>,
    #[serde(default)]
    pub augment_icons: HashMap<String, String>,
    /// Square portraits by champion id (Arena).
    #[serde(default)]
    pub champion_icons: HashMap<String, String>,
    #[serde(default)]
    pub item_classes: HashMap<String, ItemClass>,
    /// The whole price of an item, components included. Empty from a backend that does not send it.
    #[serde(default, deserialize_with = "lenient")]
    pub item_prices: HashMap<String, u32>,
    /// The items an item is built from, one level down and with repetition.
    #[serde(default, deserialize_with = "lenient")]
    pub item_components: HashMap<String, Vec<String>>,
    #[serde(default)]
    pub item_names: LocalizedNames,
    #[serde(default)]
    pub augment_names: LocalizedNames,
    #[serde(default)]
    pub augment_levels: HashMap<String, u8>,
    /// Built on the first title resolved against this catalog.
    #[serde(skip)]
    augment_titles: OnceLock<TitleIndex>,
}

impl LiveMapping {
    pub fn class(&self, item: &str) -> Option<ItemClass> {
        self.item_classes.get(item).copied()
    }

    pub fn is_legendary(&self, item: &str) -> bool {
        self.class(item).is_some_and(ItemClass::is_legendary)
    }

    /// The name in `locale`, else English, else the id made readable.
    pub fn item_name(&self, id: &str, locale: &str) -> String {
        localized(&self.item_names, id, locale)
    }

    pub fn augment_name(&self, id: &str, locale: &str) -> String {
        localized(&self.augment_names, id, locale)
    }

    pub fn icon(&self, id: &str) -> Option<&str> {
        self.item_icons.get(id).map(String::as_str)
    }

    fn augment_titles(&self) -> &TitleIndex {
        self.augment_titles.get_or_init(|| TitleIndex::new(&self.augment_names))
    }

    /// `(id, name)` of the one augment whose name in `locale` is exactly `text`.
    pub fn augment_titled(&self, locale: &str, text: &str) -> Option<(String, String)> {
        let [id] = self.augment_titles().exact(locale, text) else { return None };
        Some((id.clone(), self.augment_name(id, locale)))
    }

    /// A Legendary typed by the player: its id, or a name in any language that is its alone.
    pub fn legendary_named(&self, text: &str) -> Option<String> {
        let text = text.trim();
        let legendaries: Vec<&str> = named(&self.item_names, text).filter(|id| self.is_legendary(id)).collect();
        match legendaries[..] {
            [id] => Some(id.to_owned()),
            [] => self.is_legendary(text).then(|| text.to_owned()),
            _ => None,
        }
    }

    /// An augment typed by the player: its id, or its name in any language.
    pub fn augment_named(&self, text: &str) -> Result<String, Unnamed> {
        let text = text.trim();
        if self.augment_names.contains_key(text) {
            return Ok(text.to_owned());
        }
        let ids: Vec<&str> = named(&self.augment_names, text).collect();
        match ids[..] {
            [] => Err(Unnamed::Unknown),
            [id] => Ok(id.to_owned()),
            _ => Err(Unnamed::Shared(ids.into_iter().map(str::to_owned).collect())),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unnamed {
    Unknown,
    /// The augments that share the name (`Ataque Duplo` is Double Strike and Dual Wield).
    Shared(Vec<String>),
}

fn named<'a>(names: &'a LocalizedNames, text: &str) -> impl Iterator<Item = &'a str> {
    let wanted = text.to_lowercase();
    names
        .iter()
        .filter(move |(_, by_locale)| by_locale.values().any(|name| name.to_lowercase() == wanted))
        .map(|(id, _)| id.as_str())
}

fn localized(names: &LocalizedNames, id: &str, locale: &str) -> String {
    names
        .get(id)
        .and_then(|by_locale| {
            let named = |code: &str| by_locale.get(code).filter(|name| !name.is_empty());
            named(locale).or_else(|| named("en_us"))
        })
        .cloned()
        .unwrap_or_else(|| readable_id(id))
}

/// `rabadon_s_deathcap` -> `Rabadon S Deathcap`, as the Python `str.title()` fallback.
pub fn readable_id(id: &str) -> String {
    id.split('_')
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut chars = word.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_uppercase().chain(chars.flat_map(char::to_lowercase)).collect()
            })
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::fixture;

    #[test]
    fn a_legendary_is_named_in_any_language_and_a_snapshot_without_classes_names_none() {
        let mut mapping: LiveMapping = fixture("live_mapping_aram_mayhem");
        for named in ["hextech_gunblade", "Hextech Gunblade", "Pistola Laminar Hextec"] {
            assert_eq!(mapping.legendary_named(named).as_deref(), Some("hextech_gunblade"), "{named}");
        }
        assert_eq!(mapping.legendary_named("needlessly_large_rod"), None, "a component");
        mapping.item_classes.clear();
        assert_eq!(mapping.legendary_named("hextech_gunblade"), None, "an older snapshot cannot tell");
    }
}
