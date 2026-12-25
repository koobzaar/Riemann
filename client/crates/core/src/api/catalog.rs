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

    /// The language to ask the backend in: it refuses one it does not have.
    pub fn language(&self, locale: Locale) -> &'static str {
        let wanted = locale.backend();
        if self.locales.iter().any(|known| known == wanted) { wanted } else { Locale::default().backend() }
    }

    /// `(id, name)` of the one augment whose name in `locale` is exactly `text`. Two of one name
    /// are told apart by the color of the card's frame, else by a mark only one of them has.
    pub fn augment_titled(&self, locale: &str, text: &str, color: Option<FrameColor>) -> Option<(String, String)> {
        let ids = self.augment_titles().exact(locale, text);
        let one = |test: &dyn Fn(&str) -> bool| match ids.iter().filter(|id| test(id)).collect::<Vec<_>>()[..] {
            [id] => Some(id),
            _ => None,
        };
        let read = marks(text);
        let id = one(&|_| true)
            .or_else(|| one(&|id| color.is_some() && self.augment_rarities.get(id).and_then(|r| r.color()) == color))
            .or_else(|| one(&|id| !read.is_empty() && marks(&self.augment_name(id, locale)) == read))?;
        Some((id.clone(), self.augment_name(id, locale)))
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

/// What is neither a letter, a digit nor a space, with the full-width forms made plain.
fn marks(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_alphanumeric() && !c.is_whitespace())
        .map(|c| match c {
            '\u{ff01}'..='\u{ff5e}' => char::from_u32(u32::from(c) - 0xfee0).unwrap_or(c),
            _ => c,
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Rarity {
    Silver,
    Gold,
    Prismatic,
    #[serde(other)]
    Other,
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
    fn a_card_of_a_shared_name_is_told_by_its_frame_or_by_a_mark_of_its_own() {
        let mut mapping: LiveMapping = fixture("live_mapping_aram_mayhem");
        mapping.augment_rarities =
            HashMap::from([("dual_wield".into(), Rarity::Prismatic), ("double_strike".into(), Rarity::Silver)]);
        for (id, name) in [("get_excited", "罪恶快感"), ("get_jinxed", "罪恶快感！")] {
            mapping.augment_names.insert(id.into(), HashMap::from([("zh_cn".into(), name.into())]));
        }
        let told = |locale: &str, text: &str, color| mapping.augment_titled(locale, text, color).map(|(id, _)| id);
        assert_eq!(told("pt_br", "Ataque Duplo", Some(FrameColor::Silver)).as_deref(), Some("double_strike"));
        assert_eq!(told("pt_br", "Ataque Duplo", Some(FrameColor::Prismatic)).as_deref(), Some("dual_wield"));
        assert_eq!(told("pt_br", "Ataque Duplo", None), None);
        assert_eq!(told("zh_cn", "罪恶快感!", Some(FrameColor::Gold)).as_deref(), Some("get_jinxed"));
        assert_eq!(told("zh_cn", "罪恶快感", Some(FrameColor::Gold)), None, "the mark may have been missed");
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
