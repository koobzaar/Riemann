//! The Build panel: the shop ranking with its plan, the boots, the defense
//! verdict, the Core builds to pick from and the sell/swap advisor.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, PoisonError},
};

use super::{
    AnalysisError, Current, Work,
    defense::{DefenseSummary, summary},
    rows::{ItemRow, RowMaker, TEAR_ID, bought_as, held, tear_available},
    same_snapshot,
};
use crate::{
    api::{
        AugmentBindings, BuildFilter, BuildSource, Context, GameMode, ItemClass, ItemPool, ItemRecommendation,
        ItemsRequest, ItemsResponse, LiveMapping, MatchupReason, SwapTrigger,
    },
    i18n::Locale,
    rules::{AnalysisInputs, DisplayState},
    source::Backend,
    why::{WhyLine, logit_pp, power_lines},
};

pub const CORE_ITEMS: usize = 3;
const MAX_ITEMS: usize = 6;
/// Every boot, not the top 5 by score: the panel shows the most played pair, which a thin win
/// rate could otherwise cut (Soraka: Sorcerer's Shoes on 63 games over Ionian Boots on 1344).
const ALL_BOOTS: u32 = 50;

#[derive(Debug, Clone, PartialEq)]
pub struct BuildOption {
    pub items: Vec<ItemRow>,
    /// Bought at the start (the Tear for a Tear-built item).
    pub starters: Vec<ItemRow>,
    /// A chosen augment favors its first item.
    pub fits: bool,
    /// Summed composite score of its three items.
    pub score: Option<f64>,
    pub source: BuildSource,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SellSwap {
    pub sell: ItemRow,
    pub buy: ItemRow,
    pub trigger: SwapTrigger,
    pub reason: String,
    pub gain: String,
    pub net_gold: u32,
    pub affordable: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Items {
    pub display: DisplayState,
    /// The shop ranking; in post-core its reasons say how each item continues the build.
    pub shop: Vec<ItemRow>,
    /// Owned Legendaries, then the planned steps.
    pub path: Vec<ItemRow>,
    /// Most played first.
    pub boots: Vec<ItemRow>,
    /// The boots the enemy team asks for, when they differ from the most played.
    pub matchup_boot: Option<ItemRow>,
    pub defense: Option<DefenseSummary>,
    /// Before the first Legendary: the Core builds to pick from.
    pub builds: Vec<BuildOption>,
    pub tear: Option<ItemRow>,
    /// Nothing left to buy: 5 Legendaries and boots, or 6 Legendaries.
    pub complete: bool,
    pub post_core: bool,
    /// Legendaries the track aims for: 3 in the core phase, 5 or 6 after.
    pub target_items: usize,
    /// The Core build the player picked, until all of it is owned.
    pub selected_build: Option<Vec<String>>,
    pub swaps: Vec<SellSwap>,
}

impl Items {
    /// The Legendaries owned, in slot order.
    pub(crate) fn owned(&self) -> impl Iterator<Item = &str> {
        self.path.iter().filter(|row| row.owned).map(|row| row.id.as_str())
    }

    /// Whether something of the build `ids` is still to buy.
    pub(crate) fn lacks(&self, ids: &[String]) -> bool {
        ids.iter().any(|id| !held(self.owned(), id))
    }

    /// This panel with the build `ids` picked, for the moment until its analysis arrives.
    pub(crate) fn following(&self, ids: &[String], mapping: &LiveMapping, locale: Locale) -> Self {
        let left: Vec<&String> = ids.iter().filter(|id| !held(self.owned(), id)).collect();
        let mut shop = picks(self.shop.clone(), &left, &RowMaker::new(mapping, locale));
        // The backend opens a build with its first item, however the others rank.
        shop.sort_by_key(|row| if row.required { None } else { left.iter().position(|id| **id == row.id) });
        let owned = self.path.iter().filter(|row| row.owned);
        let path: Vec<ItemRow> = owned.chain(&shop).take(MAX_ITEMS).cloned().collect();
        Self {
            target_items: CORE_ITEMS.max(path.len()),
            shop,
            path,
            builds: Vec::new(),
            complete: false,
            post_core: false,
            selected_build: Some(ids.to_vec()),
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

pub(super) fn ask(
    backend: &dyn Backend,
    request: &ItemsRequest<'_>,
    snapshot: &str,
) -> Result<ItemsResponse, AnalysisError> {
    let response = backend.items(request)?.on_ranked_scale();
    same_snapshot(snapshot, &response.snapshot_id)?;
    Ok(response)
}

type PowerMap = HashMap<String, (f64, Vec<WhyLine>)>;

fn ask_with_power(
    backend: &dyn Backend,
    request: &ItemsRequest<'_>,
    snapshot: &str,
    rows: &RowMaker<'_>,
) -> Result<(ItemsResponse, PowerMap), AnalysisError> {
    let raw = backend.items(request)?;
    let names = rows.names();
    let raw_power: HashMap<String, (f64, Vec<WhyLine>)> = raw
        .recommendations
        .iter()
        .filter_map(|r| {
            r.score.power_score.map(|p| (r.item_id.clone(), (p, power_lines(&r.score, rows.locale, &names))))
        })
        .collect();
    let response = raw.on_ranked_scale();
    same_snapshot(snapshot, &response.snapshot_id)?;
    Ok((response, raw_power))
}

/// The item requests' context: Mayhem adds the enemy team, live stats and gold (matchup boots,
/// defense verdict and the sell/swap advisor).
pub(super) fn item_context(work: &Work, base: &Context, mapping: &crate::api::LiveMapping) -> Context {
    let mut context = base.clone();
    if work.game.mode == GameMode::AramMayhem {
        let matchup = work.game.matchup(mapping);
        context.enemies = matchup.enemies;
        context.allies = matchup.allies;
        context.player_stats = matchup.player_stats;
        // The game reports fractional gold; the request takes whole gold.
        context.current_gold = Some(work.game.gold.max(0.0).floor().min(f64::from(u32::MAX)) as u32);
    }
    context
}

fn sections(
    work: &Work,
    context: &Context,
    rows: &RowMaker<'_>,
    backend: &dyn Backend,
    current: Current<'_>,
) -> Result<Items, AnalysisError> {
    let mapping = rows.mapping;
    let snapshot = mapping.snapshot_id.as_str();
    let inventory = &context.current_items;
    let class = |id: &String| mapping.class(id);
    let owned_legendaries = inventory.iter().filter(|id| class(id).is_some_and(ItemClass::is_legendary)).count();
    // Finished non-Legendaries take a slot the build cannot use.
    let other_finished = inventory
        .iter()
        .filter(|id| {
            class(id).is_some_and(|c| !c.is_legendary() && !matches!(c, ItemClass::Component | ItemClass::Starter))
        })
        .count();
    let full_target = CORE_ITEMS.max(MAX_ITEMS.saturating_sub(other_finished));

    let mut shop_request = ItemsRequest { plan_depth: 3, ..ItemsRequest::new(context, ItemPool::Shop) };
    let selected: &[String] = work.selected_core_build.as_deref().unwrap_or_default();
    let owns = |id: &String| held(inventory.iter().map(String::as_str), id);
    let mut left: Vec<&String> = selected.iter().filter(|id| class(id).is_some() && !owns(id)).collect();
    let route = route(selected, inventory, mapping);
    shop_request.selected_core_build = &route;
    // The backend tells when the core is done. It also counts finished items that the catalog
    // does not class as Legendary, like Rite of Ruin.
    shop_request.continue_after_core = true;
    let wants_boots =
        !mapping.item_classes.is_empty() && !inventory.iter().any(|id| class(id) == Some(ItemClass::Boots));
    let boots_request = ItemsRequest { top_k: ALL_BOOTS, ..ItemsRequest::new(context, ItemPool::Boots) };

    let (shop, boots) = std::thread::scope(|scope| {
        let boots = wants_boots.then(|| super::spawn(scope, "boots", || ask(backend, &boots_request, snapshot)));
        let shop = ask_with_power(backend, &shop_request, snapshot, rows);
        (shop, boots.map(|job: Result<_, AnalysisError>| job.and_then(super::join)))
    });
    let (shop, shop_power) = shop?;
    let boots = boots.transpose()?;
    current.check()?;

    left.retain(|id| !shop.refused_core_items.contains(id));
    // The player's pick stands until all of it that the shop sells is owned, whatever else they buy.
    let following = !left.is_empty() && owned_legendaries < full_target;
    let followed = following
        && shop
            .selected_core_build_active
            .unwrap_or(owned_legendaries == 0 && shop.build_filter == BuildFilter::Matched);
    let post_core = !following && shop.warnings.iter().any(|w| w == "post_core_inference");
    let nothing_left = shop.recommendations.is_empty() && (post_core || shop.build_filter == BuildFilter::Matched);
    let complete = !following && (owned_legendaries >= full_target || nothing_left);
    let mut shop_rows = if complete { Vec::new() } else { rows.ranked_response_with_power(&shop, &shop_power) };
    if following {
        shop_rows = picks(shop_rows, &left, rows);
    }
    if post_core {
        for (row, rec) in shop_rows.iter_mut().zip(&shop.recommendations) {
            row.reason = post_core_reason(rec, rows);
            row.close_call = false;
            row.tie_with = None;
            row.variant_only = rec.pivot_reason_code.as_deref() == Some("core_variant");
        }
    }

    let owned: Vec<ItemRow> = inventory.iter().filter(|id| mapping.is_legendary(id)).map(|id| rows.owned(id)).collect();
    let room = full_target.saturating_sub(owned.len());
    // The rows are alternatives for one purchase: past the core only the plan is a sequence the shop allows.
    let mut planned: Vec<ItemRow> = if post_core && !shop.planned_path.is_empty() {
        let row = |id: &String| shop_rows.iter().find(|row| row.id == *id).cloned();
        shop.planned_path.iter().map(|s| row(&s.item_id).unwrap_or_else(|| planned_row(s, rows))).collect()
    } else if post_core || following && !followed {
        shop_rows.clone()
    } else {
        shop.planned_path
            .iter()
            .filter(|s| following || s.slot_index as usize <= CORE_ITEMS)
            .map(|s| planned_row(s, rows))
            .collect()
    };
    if following {
        planned = picks(planned, &left, rows);
    }
    if following || post_core {
        planned.truncate(room);
    }
    let target_items = if following {
        CORE_ITEMS.max(owned.len() + planned.len())
    } else if post_core || owned_legendaries >= CORE_ITEMS {
        full_target
    } else {
        CORE_ITEMS
    };
    let path: Vec<_> = owned.into_iter().chain(planned).collect();
    let needs_tear = tear_available(
        inventory,
        shop_rows.first().into_iter().chain(&path).filter(|row| !row.owned).map(|row| row.id.as_str()),
    );

    let boots_rows = boots.as_ref().map(|b| most_played_boots(b, rows)).unwrap_or_default();
    let matchup_boot = boots
        .as_ref()
        .and_then(|b| b.matchup_boot.as_ref())
        .filter(|m| boots_rows.first().is_some_and(|first| first.id != m.item_id))
        .map(|m| ItemRow { reason: matchup_reason(m.reason_code, m.count, rows), ..rows.item(&m.item_id) });
    let defense = shop.defense.as_ref().and_then(|d| summary(d, context.player_stats.as_ref(), rows));

    // Riemann's own build joins the Core builds offered, never stands alone as a picker.
    let offered: Vec<_> = if !following && shop.build_filter == BuildFilter::None && !shop.core_builds.is_empty() {
        shop.core_builds.iter().chain(&shop.riemann_build).collect()
    } else {
        Vec::new()
    };
    let builds = offered
        .into_iter()
        .map(|b| BuildOption {
            items: b.item_ids.iter().map(|id| rows.item(id)).collect(),
            starters: b
                .starter_item_ids
                .iter()
                .filter(|id| {
                    !inventory.contains(id)
                        && (id.as_str() != TEAR_ID || tear_available(inventory, b.item_ids.iter().map(String::as_str)))
                })
                .map(|id| rows.item(id))
                .collect(),
            fits: b.fits_chosen_augments,
            score: b.total_score,
            source: b.source,
        })
        .collect();
    let tear = rows.sells_tear().then(|| ItemRow {
        owned: !needs_tear && inventory.iter().any(|id| id == TEAR_ID || super::rows::built_from_tear(id)),
        ..rows.item(TEAR_ID)
    });
    let selected_build = following.then(|| selected.to_vec());
    let swaps = shop
        .sell_suggestions
        .iter()
        .map(|s| SellSwap {
            sell: ItemRow { name: s.sell_display_name.clone(), ..rows.owned(&s.sell_item_id) },
            buy: ItemRow { name: s.buy_display_name.clone(), ..rows.item(&s.buy_item_id) },
            trigger: s.trigger,
            reason: s.reason_message.clone(),
            gain: logit_pp(rows.locale, s.score_gain),
            net_gold: s.net_gold_cost,
            affordable: s.affordable_now,
        })
        .collect();

    Ok(Items {
        display: work.display,
        shop: shop_rows,
        path,
        boots: boots_rows,
        matchup_boot,
        defense,
        builds,
        tear,
        complete,
        post_core,
        target_items,
        selected_build,
        swaps,
    })
}

/// The build as the backend follows it: three items at most, every owned Legendary among them.
/// One from outside the build takes the place of the build's last.
fn route(selected: &[String], inventory: &[String], mapping: &LiveMapping) -> Vec<String> {
    let owned = || inventory.iter().filter(|id| mapping.is_legendary(id)).map(|id| bought_as(id));
    if selected.is_empty() || owned().all(|id| selected.iter().any(|pick| pick == id)) {
        return selected.to_vec();
    }
    let mut route: Vec<String> = Vec::with_capacity(CORE_ITEMS);
    for id in owned().chain(selected.iter().map(String::as_str)) {
        if route.len() < CORE_ITEMS && !route.iter().any(|taken| taken == id) {
            route.push(id.to_owned());
        }
    }
    route
}

/// The rows of the player's build: what an augment asks for and the picks the backend ranked,
/// then the picks it left out.
fn picks(mut ranked: Vec<ItemRow>, left: &[&String], rows: &RowMaker<'_>) -> Vec<ItemRow> {
    let all = ranked.len();
    ranked.retain(|row| row.required || left.contains(&&row.id));
    if ranked.len() < all {
        for row in &mut ranked {
            // The runner-up may be an item outside the build.
            row.close_call = false;
            row.tie_with = None;
        }
    }
    let unranked = left.iter().filter(|id| !ranked.iter().any(|row| row.id == ***id)).map(|id| rows.item(id));
    let unranked: Vec<ItemRow> = unranked.collect();
    ranked.extend(unranked);
    ranked
}

fn planned_row(step: &crate::api::PlannedStep, rows: &RowMaker<'_>) -> ItemRow {
    let mut row = rows.item(&step.item_id);
    if !row.tear {
        row.reason = match step.evidence {
            Some(crate::api::Evidence::Slot) => rows.locale.tf("graph.slot", &[("slot", &step.slot_index.to_string())]),
            Some(crate::api::Evidence::AllFallback) => rows.locale.t("graph.all").to_owned(),
            Some(crate::api::Evidence::Pivot) => rows.locale.t("flow.build_synergy").to_owned(),
            Some(crate::api::Evidence::Other) | None => String::new(),
        };
    }
    row
}

fn post_core_reason(rec: &crate::api::ItemRecommendation, rows: &RowMaker<'_>) -> String {
    let locale = rows.locale;
    if let Some(component) = rec.score.reasons.iter().find(|r| r.code == "owned_component") {
        return locale.tf("flow.builds_from", &[("component", &component.message)]);
    }
    locale
        .t(match rec.pivot_reason_code.as_deref() {
            Some("build_extension") => "flow.build_extension",
            Some("core_variant") => "flow.core_variant",
            Some("champion_pool") => "flow.champion_pool",
            _ => "flow.build_synergy",
        })
        .to_owned()
}

/// The boots most players buy (OP.GG's order) with their games count, ranked in that order.
/// The panel shows the first; a sample that is not a number counts as none.
fn most_played_boots(response: &ItemsResponse, rows: &RowMaker<'_>) -> Vec<ItemRow> {
    let games = |rec: &ItemRecommendation| {
        let sample = rec.score.effective_sample_size;
        if sample.is_finite() { sample } else { f64::NEG_INFINITY }
    };
    let mut by_games: Vec<&ItemRecommendation> = response.recommendations.iter().collect();
    by_games.sort_by(|a, b| games(b).total_cmp(&games(a)));
    rows.ranked(&by_games, response.inferred_slot_index)
        .into_iter()
        .zip(by_games)
        .map(|(row, rec)| ItemRow { reason: rows.locale.games(rec.score.effective_sample_size), ..row })
        .collect()
}

fn matchup_reason(code: MatchupReason, count: u32, rows: &RowMaker<'_>) -> String {
    let key = match code {
        MatchupReason::Marksmen => "flow.matchup_marksmen",
        MatchupReason::MagicDamage => "flow.matchup_magic_damage",
        MatchupReason::CrowdControl => "flow.matchup_crowd_control",
        MatchupReason::Other => "flow.matchup_other",
    };
    rows.locale.tf(key, &[("count", &count.to_string())])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{api::LiveMapping, testing::fixture};

    #[test]
    fn boots_are_ranked_by_games_and_a_sample_that_is_not_a_number_comes_last() {
        let mapping: LiveMapping = fixture("live_mapping_aram_mayhem");
        let mut boots: ItemsResponse = fixture("items_boots");
        boots.recommendations[0].score.effective_sample_size = f64::NAN;
        let unknown = boots.recommendations[0].item_id.clone();
        let rows = most_played_boots(&boots, &RowMaker::new(&mapping, Locale::get("en_us")));
        let ids: Vec<&str> = rows.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(ids[..2], ["sorcerer_s_shoes", "mercury_s_treads"]);
        assert_eq!(ids.last(), Some(&unknown.as_str()));
    }
}
