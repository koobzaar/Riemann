//! Asks the backend for the shop and the boots, and puts the build together from the answers.

use super::{
    AnalysisError, Current, Work,
    items::{BuildOption, CORE_ITEMS, Items, MAX_ITEMS, Matchup, TearOffer},
    rows::{ItemRow, RowMaker, TEAR_ID, TearState, bought_as, follow_tears, held},
    sales::sale,
    same_snapshot,
};
use crate::{
    api::{
        BuildFilter, Context, CoreBuildOption, DefenseMatchup, Evidence, GameMode, ItemClass, ItemPool,
        ItemRecommendation, ItemsRequest, ItemsResponse, LiveMapping, MatchupReason, PlannedStep, gain_of,
    },
    source::Backend,
    why::Points,
};

/// Every boot, not the top 5 by score: the panel shows the most played pair, which a thin win
/// rate could otherwise cut (Soraka: Sorcerer's Shoes on 63 games over Ionian Boots on 1344).
const ALL_BOOTS: u32 = 50;

fn ask(backend: &dyn Backend, request: &ItemsRequest<'_>, snapshot: &str) -> Result<ItemsResponse, AnalysisError> {
    let response = backend.items(request)?;
    same_snapshot(snapshot, &response.snapshot_id)?;
    Ok(response)
}

/// The item requests' context: Mayhem adds the enemy team, live stats and gold (matchup boots,
/// defense verdict and the sell/swap advisor).
pub(super) fn item_context(work: &Work, base: &Context, mapping: &LiveMapping) -> Context {
    let mut context = base.clone();
    if work.game.mode == GameMode::AramMayhem {
        let matchup = work.game.matchup(mapping);
        context.enemies = matchup.enemies;
        context.allies = matchup.allies;
        context.player_stats = matchup.player_stats;
        context.current_gold = Some(work.game.whole_gold());
    }
    context
}

pub(super) fn sections(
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
    let owned_boots = inventory.iter().find(|id| class(id) == Some(ItemClass::Boots)).map(|id| rows.owned(id));
    let wants_boots = !mapping.item_classes.is_empty() && owned_boots.is_none();
    let boots_request = ItemsRequest { top_k: ALL_BOOTS, ..ItemsRequest::new(context, ItemPool::Boots) };

    let (shop, boots) = std::thread::scope(|scope| {
        let boots = wants_boots.then(|| super::spawn(scope, "boots", || ask(backend, &boots_request, snapshot)));
        let shop = ask(backend, &shop_request, snapshot);
        (shop, boots.map(|job: Result<_, AnalysisError>| job.and_then(super::join)))
    });
    let shop = shop?;
    let boots = boots.transpose()?;
    current.check()?;

    let refused: Vec<ItemRow> =
        left.iter().filter(|id| shop.refused_core_items.contains(id)).map(|id| rows.item(id)).collect();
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

    let ranked = rows.ranked(&shop.recommendations);
    let sales = shop.sell_suggestions.iter().filter_map(|suggestion| sale(suggestion, &ranked, rows)).collect();
    let mut shop_rows = if complete { Vec::new() } else { ranked };
    if following {
        shop_rows = picks(shop_rows, &left, rows);
    }
    if post_core {
        for (row, rec) in shop_rows.iter_mut().zip(&shop.recommendations) {
            row.reason = post_core_reason(rec, rows);
            row.variant_only = rec.pivot_reason_code.as_deref() == Some("core_variant");
        }
    }

    let owned: Vec<ItemRow> = inventory.iter().filter(|id| mapping.is_legendary(id)).map(|id| rows.owned(id)).collect();
    // The rows are alternatives for one purchase: past the core only the plan is a sequence the shop allows.
    let planned: Vec<ItemRow> = if complete {
        Vec::new()
    } else if (post_core || following && !followed) && (following || shop.planned_path.is_empty()) {
        shop_rows.clone()
    } else {
        shop.planned_path
            .iter()
            .filter(|step| following || post_core || step.slot_index as usize <= CORE_ITEMS)
            .map(|step| planned_row(step, &shop_rows, rows))
            .collect()
    };
    let planned = if following { picks(planned, &left, rows) } else { planned };
    let target = if following {
        MAX_ITEMS
    } else if post_core || owned_legendaries >= CORE_ITEMS {
        full_target
    } else {
        CORE_ITEMS
    };
    let mut path = plan(owned, &shop_rows, planned, target);
    follow_tears(&mut path, inventory);
    for row in &mut shop_rows {
        follow_tears(std::iter::once(row), inventory);
    }

    let boots_rows = boots.as_ref().map(|b| most_played_boots(b, rows)).unwrap_or_default();
    let matchup_boot = boots
        .as_ref()
        .and_then(|b| b.matchup_boot.as_ref())
        .filter(|m| boots_rows.first().is_some_and(|first| first.id != m.item_id))
        .map(|m| {
            let row = boots_rows.iter().find(|row| row.id == m.item_id).cloned();
            ItemRow {
                reason: matchup_reason(m.reason_code, m.count, rows),
                ..row.unwrap_or_else(|| rows.item(&m.item_id))
            }
        });

    // Riemann's own build joins the Core builds offered, never stands alone as a picker.
    let builds = if !following && shop.build_filter == BuildFilter::None && !shop.core_builds.is_empty() {
        let ranked = |id: &str| shop_rows.iter().find(|row| row.id == id).cloned();
        let options = shop.core_builds.iter().chain(&shop.riemann_build);
        options.map(|build| build_option(build, ranked, rows, inventory)).collect()
    } else {
        Vec::new()
    };
    Ok(Items {
        display: work.display,
        bag: inventory.clone(),
        tear: tear_to_buy(&path, rows),
        ranked_first: shop_rows.first().map(|row| row.id.clone()),
        shop: shop_rows,
        path,
        owned_boots,
        boots: boots_rows,
        matchup_boot,
        matchup: shop.defense.filter(usable).map(|defense| Matchup { defense, stats: context.player_stats }),
        builds,
        complete,
        post_core,
        selected_build: following.then(|| selected.to_vec()),
        refused,
        sales,
    })
}

/// Health is the unit every value is told in.
fn usable(defense: &DefenseMatchup) -> bool {
    let values = [defense.value_armor, defense.value_mr, defense.value_health, defense.physical_share];
    values.iter().all(|value| value.is_finite() && *value >= 0.0) && defense.value_health > 0.0
}

fn build_option(
    build: &CoreBuildOption,
    ranked: impl Fn(&str) -> Option<ItemRow>,
    rows: &RowMaker<'_>,
    inventory: &[String],
) -> BuildOption {
    let mut items: Vec<ItemRow> = build.item_ids.iter().map(|id| ranked(id).unwrap_or_else(|| rows.item(id))).collect();
    follow_tears(&mut items, inventory);
    let wants_tear = items.iter().any(|row| row.tear == Some(TearState::Buy));
    BuildOption {
        starters: build
            .starter_item_ids
            .iter()
            .filter(|id| !inventory.contains(id) && (id.as_str() != TEAR_ID || wants_tear))
            .map(|id| rows.item(id))
            .collect(),
        items,
        fits: build.fits_chosen_augments,
        gain: build.total_score.and_then(|score| Points::of(gain_of(score))),
        games: build.games,
        source: build.source,
    }
}

/// The Legendaries owned, what to buy next and the plan after it, each once.
pub(super) fn plan(owned: Vec<ItemRow>, shop: &[ItemRow], planned: Vec<ItemRow>, target: usize) -> Vec<ItemRow> {
    let mut path = owned;
    for row in shop.first().cloned().into_iter().chain(planned) {
        if path.len() < target && !path.iter().any(|seen| seen.id == row.id) {
            path.push(row);
        }
    }
    path
}

pub(super) fn tear_to_buy(path: &[ItemRow], rows: &RowMaker<'_>) -> Option<TearOffer> {
    let becomes = path.iter().find(|row| !row.owned && row.tear == Some(TearState::Buy))?;
    Some(TearOffer {
        tear: rows.item(TEAR_ID),
        becomes: becomes.name.clone(),
        second: path.iter().any(|row| row.owned && bought_as(&row.id) != row.id),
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
pub(super) fn picks(mut ranked: Vec<ItemRow>, left: &[&String], rows: &RowMaker<'_>) -> Vec<ItemRow> {
    let all = ranked.len();
    ranked.retain(|row| row.required || left.contains(&&row.id));
    if ranked.len() < all {
        for row in &mut ranked {
            // The runner-up may be an item outside the build.
            row.tied_with = None;
        }
    }
    let unranked = left.iter().filter(|id| !ranked.iter().any(|row| row.id == ***id)).map(|id| rows.item(id));
    let unranked: Vec<ItemRow> = unranked.collect();
    ranked.extend(unranked);
    ranked
}

/// The step as the shop ranks it now, else by name with where the plan found it.
fn planned_row(step: &PlannedStep, shop: &[ItemRow], rows: &RowMaker<'_>) -> ItemRow {
    if let Some(ranked) = shop.iter().find(|row| row.id == step.item_id) {
        return ranked.clone();
    }
    let reason = match step.evidence {
        Some(Evidence::Slot) => rows.locale.tf("panel.later_slot", &[("slot", &step.slot_index.to_string())]),
        Some(Evidence::AllFallback) => rows.locale.t("panel.later_any_slot").to_owned(),
        Some(Evidence::Pivot) => rows.locale.t("panel.later_fits").to_owned(),
        Some(Evidence::Other) | None => String::new(),
    };
    ItemRow { reason, ..rows.item(&step.item_id) }
}

fn post_core_reason(rec: &ItemRecommendation, rows: &RowMaker<'_>) -> String {
    let locale = rows.locale;
    if let Some(component) = rec.score.reasons.iter().find(|r| r.code == "owned_component") {
        return locale.tf("reason.owned_component", &[("component", &component.message)]);
    }
    let code = rec.pivot_reason_code.as_deref().unwrap_or_default();
    locale.lookup(&format!("reason.{code}")).filter(|text| !text.contains('{')).unwrap_or_default().to_owned()
}

/// The boots most players buy (OP.GG's order), most played first. A sample that is not a number
/// counts as none.
fn most_played_boots(response: &ItemsResponse, rows: &RowMaker<'_>) -> Vec<ItemRow> {
    let games = |rec: &ItemRecommendation| {
        let sample = rec.score.effective_sample_size;
        if sample.is_finite() { sample } else { f64::NEG_INFINITY }
    };
    // Each pair keeps the rival it has in the backend's own order.
    let mut ranked: Vec<(f64, ItemRow)> =
        response.recommendations.iter().map(games).zip(rows.ranked(&response.recommendations)).collect();
    ranked.sort_by(|(a, _), (b, _)| b.total_cmp(a));
    ranked.into_iter().map(|(_, row)| ItemRow { tied_with: None, ..row }).collect()
}

fn matchup_reason(code: MatchupReason, count: u32, rows: &RowMaker<'_>) -> String {
    let key = match code {
        MatchupReason::Marksmen => "panel.boots_marksmen",
        MatchupReason::MagicDamage => "panel.boots_magic",
        MatchupReason::CrowdControl => "panel.boots_control",
        MatchupReason::Other => "panel.boots_matchup",
    };
    rows.locale.tf(key, &[("count", &count.to_string())])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{i18n::Locale, testing::fixture};

    #[test]
    fn boots_are_ranked_by_games_and_a_sample_that_is_not_a_number_comes_last() {
        let mapping: LiveMapping = fixture("live_mapping_aram_mayhem");
        let mut boots: ItemsResponse = fixture("items_boots");
        boots.recommendations[0].score.effective_sample_size = f64::NAN;
        let unknown = boots.recommendations[0].item_id.clone();
        let rows = most_played_boots(&boots, &RowMaker::new(&mapping, Locale::get("en_us"), &[]));
        let ids: Vec<&str> = rows.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(ids[..2], ["sorcerer_s_shoes", "mercury_s_treads"]);
        assert_eq!(ids.last(), Some(&unknown.as_str()));
    }
}
