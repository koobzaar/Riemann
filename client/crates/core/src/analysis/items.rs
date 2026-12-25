//! The Build panel's data: what to buy next and why, the build it belongs to, and the last answer
//! kept while nothing it depends on changes.

use std::sync::{Arc, Mutex, PoisonError};

use super::{
    AnalysisError, Current, Work,
    rows::{ItemRow, RowMaker, follow_tears, held},
    sales::Sale,
    scored::Over,
    shop::{picks, plan, sections, tear_to_buy},
};
use crate::{
    api::{AugmentBindings, BuildSource, Context, DefenseMatchup, LiveMapping, PlayerStats},
    i18n::Locale,
    rules::{AnalysisInputs, DisplayState},
    source::Backend,
    why::Points,
};

pub const CORE_ITEMS: usize = 3;
pub const MAX_ITEMS: usize = 6;

#[derive(Debug, Clone, PartialEq)]
pub struct BuildOption {
    pub items: Vec<ItemRow>,
    /// Bought at the start (the Tear for a Tear-built item).
    pub starters: Vec<ItemRow>,
    /// A chosen augment favors its first item.
    pub fits: bool,
    /// What its items add together.
    pub gain: Option<Points>,
    /// Zero for a build nobody was seen playing.
    pub games: u32,
    pub source: BuildSource,
}

/// The Tear to buy now, so it stacks while the rest is bought.
#[derive(Debug, Clone, PartialEq)]
pub struct TearOffer {
    pub tear: ItemRow,
    /// The name of the item it will become.
    pub becomes: String,
    /// The first has already transformed.
    pub second: bool,
}

/// The enemy team's damage, and what each defensive stat is worth against it.
#[derive(Debug, Clone, PartialEq)]
pub struct Matchup {
    pub defense: DefenseMatchup,
    pub stats: Option<PlayerStats>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Items {
    pub display: DisplayState,
    /// The canonical items in the bag, components included.
    pub bag: Vec<String>,
    /// The item the backend ranks first, whatever the panel leads with.
    pub ranked_first: Option<String>,
    /// The shop ranking, best first.
    pub shop: Vec<ItemRow>,
    /// The build in buying order: the Legendaries owned, the next item, then the later ones.
    pub path: Vec<ItemRow>,
    pub owned_boots: Option<ItemRow>,
    /// Most played first.
    pub boots: Vec<ItemRow>,
    /// The boots the enemy team asks for, when they differ from the most played.
    pub matchup_boot: Option<ItemRow>,
    pub matchup: Option<Matchup>,
    /// Before the first Legendary: the Core builds to pick from.
    pub builds: Vec<BuildOption>,
    pub tear: Option<TearOffer>,
    /// Nothing left to buy: 5 Legendaries and boots, or 6 Legendaries.
    pub complete: bool,
    pub post_core: bool,
    /// The Core build the player picked, until all of it is owned.
    pub selected_build: Option<Vec<String>>,
    /// Items of that build the shop does not sell beside the ones owned.
    pub refused: Vec<ItemRow>,
    pub sales: Vec<Sale>,
}

impl Items {
    /// The Legendaries owned, in slot order.
    pub(crate) fn owned(&self) -> impl Iterator<Item = &str> {
        self.path.iter().filter(|row| row.owned).map(|row| row.id.as_str())
    }

    pub(crate) fn owns(&self, id: &str) -> bool {
        held(self.bag.iter().map(String::as_str), id)
    }

    /// Whether something of the build `ids` is still to buy.
    pub(crate) fn lacks(&self, ids: &[String]) -> bool {
        ids.iter().any(|id| !held(self.owned(), id))
    }

    /// This panel with `id` as the next to buy, as the player wants it.
    pub(crate) fn leading_with(&self, id: &str, mapping: &LiveMapping, locale: Locale) -> Self {
        let rows = RowMaker::new(mapping, locale, &self.bag);
        let known = self.shop.iter().chain(&self.path).find(|row| row.id == id && !row.owned);
        let first = known.cloned().unwrap_or_else(|| rows.item(id));
        let rest = self.shop.iter().filter(|row| row.id != id).cloned();
        let shop: Vec<ItemRow> = std::iter::once(first).chain(rest).collect();
        let (owned, planned): (Vec<ItemRow>, Vec<ItemRow>) = self.path.iter().cloned().partition(|row| row.owned);
        let target = self.path.len().max(owned.len() + 1);
        let mut path = plan(owned, &shop, planned, target);
        follow_tears(&mut path, &self.bag);
        Self { tear: tear_to_buy(&path, &rows), shop, path, ..self.clone() }
    }

    /// This panel with `id` still first, when the data cannot tell it from the item that passed it:
    /// a build that changes for nothing helps nobody.
    pub(crate) fn holding(&self, id: &str, mapping: &LiveMapping, locale: Locale) -> Option<Self> {
        let mut shop = self.shop.clone();
        let [first, second, ..] = &mut shop[..] else { return None };
        if second.id != id || first.required || first.tied_with.take().is_none() {
            return None;
        }
        second.tied_with = Some(first.name.clone());
        if let (Some(scored), Some(passed)) = (&mut second.scored, &first.scored) {
            scored.over = passed.over.as_ref().map(|over| Over {
                name: first.name.clone(),
                chance: 1.0 - over.chance,
                gain: passed.gain,
                range: passed.range,
            });
        }
        Some(Self { shop, ..self.clone() }.leading_with(id, mapping, locale))
    }

    /// This panel with the build `ids` picked, for the moment until its analysis arrives.
    pub(crate) fn following(&self, ids: &[String], mapping: &LiveMapping, locale: Locale) -> Self {
        let rows = RowMaker::new(mapping, locale, &self.bag);
        let left: Vec<&String> = ids.iter().filter(|id| !held(self.owned(), id)).collect();
        let mut shop = picks(self.shop.clone(), &left, &rows);
        // The backend opens a build with its first item, however the others rank.
        shop.sort_by_key(|row| if row.required { None } else { left.iter().position(|id| **id == row.id) });
        let owned = self.path.iter().filter(|row| row.owned).cloned().collect();
        let mut path = plan(owned, &shop, shop.clone(), MAX_ITEMS);
        follow_tears(&mut path, &self.bag);
        Self {
            tear: tear_to_buy(&path, &rows),
            shop,
            path,
            builds: Vec::new(),
            complete: false,
            post_core: false,
            selected_build: Some(ids.to_vec()),
            refused: Vec::new(),
            ..self.clone()
        }
    }
}

/// The last Build panel and what it depends on. An offer, a reroll or a retry changes none of
/// it, so the panel is reused instead of asked for again: the shop request is the backend's
/// heaviest, and the badges would wait on it. The match counts as the engine counts it
/// (`AnalysisInputs`), so passive gold and fractional stats do not ask again either.
#[derive(Debug, Default)]
pub struct LastItems {
    last: Mutex<Option<(ItemsKey, Items)>>,
}

#[derive(Debug, PartialEq)]
struct ItemsKey {
    game: AnalysisInputs,
    chosen: Vec<String>,
    binding: Option<AugmentBindings>,
    selected_core_build: Option<Vec<String>>,
    locale: Locale,
    catalog: CatalogInUse,
}

/// The catalog by identity: one downloaded again (another backend, a re-sync) is another Build
/// panel, even under the same snapshot id.
#[derive(Debug)]
struct CatalogInUse(Arc<LiveMapping>);

impl PartialEq for CatalogInUse {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl LastItems {
    pub(super) fn sections(
        &self,
        work: &Work,
        context: &Context,
        catalog: &Arc<LiveMapping>,
        rows: &RowMaker<'_>,
        backend: &dyn Backend,
        current: Current<'_>,
    ) -> Result<Items, AnalysisError> {
        let key = ItemsKey {
            game: AnalysisInputs::of(&work.game, Some(catalog)),
            chosen: work.chosen.clone(),
            binding: work.binding.clone(),
            selected_core_build: work.selected_core_build.clone(),
            locale: rows.locale,
            catalog: CatalogInUse(Arc::clone(catalog)),
        };
        if let Some((_, items)) = self.lock().as_ref().filter(|(last, _)| *last == key) {
            return Ok(Items { display: work.display, ..items.clone() });
        }
        let items = sections(work, context, rows, backend, current)?;
        *self.lock() = Some((key, items.clone()));
        Ok(items)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Option<(ItemsKey, Items)>> {
        self.last.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
