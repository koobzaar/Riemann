//! The live-mapping catalog: Live Client numbers and aliases to canonical ids, names, icons.

use std::{
    collections::{HashMap, HashSet},
    sync::OnceLock,
};

use riemann_vision::FrameColor;
use serde::{Deserialize, Serialize};

use super::{LocalizedNames, lenient, titles::TitleIndex};
use crate::i18n::Locale;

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
    /// The game patch it was built from. An older backend says it only in `/health`.
    #[serde(default, deserialize_with = "lenient")]
    pub patch: Option<String>,
    /// The languages it has names in. A backend that does not say has English and Portuguese.
    #[serde(default = "first_locales", deserialize_with = "lenient")]
    pub locales: Vec<String>,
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
    #[serde(default, deserialize_with = "lenient")]
    pub augment_rarities: HashMap<String, Rarity>,
    /// The stat shards of an anvil, which the game shows on cards like an augment's. A backend
    /// that does not send them leaves those cards unread.
    #[serde(default, deserialize_with = "lenient")]
    pub shard_names: LocalizedNames,
    /// Built on the first title resolved against this catalog.
    #[serde(skip)]
    augment_titles: OnceLock<TitleIndex>,
    #[serde(skip)]
    shard_titles: OnceLock<TitleIndex>,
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

    /// The language to ask the backend in: it refuses one it does not have.
    pub fn language(&self, locale: Locale) -> &'static str {
        let wanted = locale.backend();
        if self.locales.iter().any(|known| known == wanted) { wanted } else { Locale::default().backend() }
    }

    /// `(id, name)` of every augment whose name in `locale` is exactly `text`: more than one when
    /// they share it, which only what else the card shows can tell apart.
    pub fn augments_titled(&self, locale: &str, text: &str) -> Vec<(String, String)> {
        let ids = self.augment_titles().exact(locale, text);
        ids.iter().map(|id| (id.clone(), self.augment_name(id, locale))).collect()
    }

    /// Whether `text` is exactly the name of a stat shard in `locale`.
    pub fn shard_titled(&self, locale: &str, text: &str) -> bool {
        let titles = self.shard_titles.get_or_init(|| TitleIndex::new(&self.shard_names));
        !titles.exact(locale, text).is_empty()
    }

    /// The color of the frame the game draws around an augment's card.
    pub fn augment_color(&self, id: &str) -> Option<FrameColor> {
        self.augment_rarities.get(id).and_then(|rarity| rarity.color())
    }

    /// Every augment as `(id, name)`, by name, for the player to pick from. Two of one name also
    /// say their English one.
    pub fn augment_choices(&self, locale: &str) -> Vec<(String, String)> {
        let mut choices: Vec<(String, String)> =
            self.augment_names.keys().map(|id| (self.augment_name(id, locale), id.clone())).collect();
        choices.sort();
        let twins: HashSet<String> =
            choices.windows(2).filter(|pair| pair[0].0 == pair[1].0).map(|pair| pair[0].0.clone()).collect();
        let told = |name: String, id: &str| {
            if twins.contains(&name) { format!("{name} ({})", self.augment_name(id, "en_us")) } else { name }
        };
        choices.into_iter().map(|(name, id)| (id.clone(), told(name, &id))).collect()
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

fn first_locales() -> Vec<String> {
    ["en_us", "pt_br"].map(str::to_owned).to_vec()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(from = "String")]
pub enum Rarity {
    Silver,
    Gold,
    Prismatic,
    Other,
}

impl From<String> for Rarity {
    /// The backend writes them in lowercase.
    fn from(name: String) -> Self {
        let named = |rarity: &str| name.eq_ignore_ascii_case(rarity);
        if named("silver") {
            Self::Silver
        } else if named("gold") {
            Self::Gold
        } else if named("prismatic") {
            Self::Prismatic
        } else {
            Self::Other
        }
    }
}

impl Rarity {
    fn color(self) -> Option<FrameColor> {
        match self {
            Self::Silver => Some(FrameColor::Silver),
            Self::Gold => Some(FrameColor::Gold),
            Self::Prismatic => Some(FrameColor::Prismatic),
            Self::Other => None,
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
    fn two_augments_of_one_name_can_be_told_apart_in_the_list() {
        let mapping: LiveMapping = fixture("live_mapping_aram_mayhem");
        let choices = mapping.augment_choices("pt_br");
        let of = |id: &str| choices.iter().find(|(known, _)| known == id).map(|(_, name)| name.as_str());
        assert_eq!(of("dual_wield"), Some("Ataque Duplo (Dual Wield)"));
        assert_eq!(of("double_strike"), Some("Ataque Duplo (Double Strike)"));
        assert_eq!(of("goliath"), Some("Golias"));
        let names: HashSet<&str> = choices.iter().map(|(_, name)| name.as_str()).collect();
        assert_eq!(names.len(), mapping.augment_names.len(), "no two alike");
    }

    #[test]
    fn the_rarities_are_read_as_the_backend_writes_them() {
        let path = format!("{}/tests/fixtures/api/live_mapping_aram_mayhem.json", env!("CARGO_MANIFEST_DIR"));
        let recorded = std::fs::read_to_string(path).expect("recorded fixture");
        let mut answer: serde_json::Value = serde_json::from_str(&recorded).expect("JSON");
        // The recording is from before the backend sent them.
        answer["augment_rarities"] = serde_json::json!({"dual_wield": "prismatic", "double_strike": "silver", "goliath": "gold", "new": "mythic"});
        let mapping: LiveMapping = serde_json::from_value(answer).expect("matches the contract");
        let rarity = |id: &str| mapping.augment_rarities.get(id).copied();
        assert_eq!(rarity("new"), Some(Rarity::Other), "one the client does not know costs no other");
        let colors = ["dual_wield", "double_strike", "goliath", "new"].map(|id| mapping.augment_color(id));
        let expected = [Some(FrameColor::Prismatic), Some(FrameColor::Silver), Some(FrameColor::Gold), None];
        assert_eq!(colors, expected);
    }

    #[test]
    fn a_title_names_every_augment_that_shares_it_and_a_shard_is_no_augment() {
        let mut mapping: LiveMapping = fixture("live_mapping_aram_mayhem");
        let ids = |text: &str| {
            let mut ids: Vec<String> = mapping.augments_titled("pt_br", text).into_iter().map(|(id, _)| id).collect();
            ids.sort();
            ids
        };
        assert_eq!(ids("ataque  DUPLO"), ["double_strike", "dual_wield"]);
        assert_eq!(ids("Golias"), ["goliath"]);
        assert!(ids("Fragmento de Poder").is_empty());
        assert!(!mapping.shard_titled("pt_br", "Fragmento de Poder"), "a backend that names no shard");
        let might = HashMap::from([("pt_br".to_owned(), "Fragmento de Poder".to_owned())]);
        mapping.shard_names.insert("statanvil_hybrid2".into(), might);
        mapping.shard_titles = OnceLock::new();
        assert!(mapping.shard_titled("pt_br", "FRAGMENTO DE PODER"));
        assert!(!mapping.shard_titled("en_us", "Fragmento de Poder"), "only the language read");
        assert!(!mapping.shard_titled("pt_br", "Golias"));
    }

    #[test]
    fn a_backend_is_asked_only_in_a_language_it_has() {
        let mut mapping: LiveMapping = fixture("live_mapping_aram_mayhem");
        let chinese = Locale::get("zh_cn");
        assert_eq!(mapping.language(chinese), "en_us", "one from before Chinese does not list its languages");
        assert_eq!(mapping.language(Locale::get("pt_br")), "pt_br");
        mapping.locales.push("zh_cn".into());
        assert_eq!(mapping.language(chinese), "zh_cn");
    }
}
