//! The Build panel's content: which layout the build's phase calls for, and what each part says.

use serde::Serialize;

use super::{
    footer::{Footer, delta_tone, footer},
    tile::{Step, Tile},
};
use crate::{
    analysis::{BuildOption, CORE_ITEMS, ItemRow, Items, SellSwap, TEAR_ID},
    api::{BuildSource, SwapTrigger},
    i18n::{Locale, Sign},
    why::Tone,
};

const SWAPS: usize = 2;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Labeled {
    pub label: String,
    pub tile: Tile,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Hero {
    pub label: String,
    pub tile: Tile,
    /// `+2,1 pp`, coloured; and `1.344 jogos`.
    pub stat: Option<(String, Tone)>,
    pub games: Option<String>,
    /// The runner-up of a close call, with its win-rate delta.
    pub tie: Option<(Labeled, Option<String>)>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BuildCard {
    pub name: String,
    pub tag: (String, Tone),
    pub starters: Vec<Tile>,
    pub items: Vec<Tile>,
    /// Clicking the card selects this build.
    pub ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SwapRow {
    pub sell: Tile,
    pub buy: Tile,
    pub headline: String,
    pub detail: (String, Tone),
    pub ready: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Track {
    pub hero: Option<Hero>,
    pub heading: (String, Tone),
    pub count: String,
    /// Legendaries the track has room for (tile size follows it).
    pub target: usize,
    pub steps: Vec<Tile>,
    /// Build slots no plan reaches yet.
    pub open_slots: usize,
    /// The Tear is next: "Next item · before Seraph's Embrace" and its name.
    pub tear_for: Option<String>,
    pub tear_next: Option<(String, String)>,
    pub swaps: Option<((String, Tone), Vec<SwapRow>)>,
    pub footer: Footer,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "layout", rename_all = "snake_case")]
pub enum Body {
    Picker { required: Option<Box<Labeled>>, heading: String, hint: String, builds: Vec<BuildCard>, footer: Footer },
    CoreComplete { heading: String, count: String, choices: Vec<(Tile, String)>, footer: Option<Footer> },
    Track(Box<Track>),
    Footer(Footer),
    Arena(Box<super::arena::ArenaBody>),
    Empty { text: String },
}

pub(super) fn preview(items: &Items) -> Option<Tile> {
    if items.complete {
        return None;
    }
    let steps = steps(items);
    let row = steps
        .iter()
        .find(|(r, s)| r.id == TEAR_ID && *s != Step::Owned)
        .or_else(|| steps.iter().find(|(_, s)| *s == Step::Next))
        .map(|(row, _)| *row)
        .or(items.shop.first())
        .or(items.builds.first().and_then(|build| build.items.first()))?;
    Some(Tile { ledger: None, ..Tile::of(row) })
}

/// What the button beside the bar does, as a locale key.
pub(super) fn switch(items: &Items, released: bool) -> Option<&'static str> {
    if items.selected_build.is_none() {
        return (released && items.builds.is_empty() && !items.complete).then_some("ui.restore_build");
    }
    Some(if items.path.iter().any(|item| item.owned) { "ui.release_build" } else { "ui.switch_build" })
}

pub(super) fn body(items: &Items, locale: Locale) -> Body {
    let footer = footer(items, locale);
    if !items.builds.is_empty() {
        return picker(items, footer, locale);
    }
    if items.post_core && items.target_items <= CORE_ITEMS {
        return Body::CoreComplete {
            heading: locale.t("ui.core_complete").to_owned(),
            count: format!("{CORE_ITEMS}/{CORE_ITEMS}"),
            choices: items.shop.iter().take(CORE_ITEMS).map(|r| (Tile::of(r), r.reason.clone())).collect(),
            // The matchup advice matters most late in the game.
            footer: (!items.boots.is_empty() || items.defense.is_some()).then_some(footer),
        };
    }
    if !items.shop.is_empty() || items.complete {
        return Body::Track(Box::new(track(items, footer, locale)));
    }
    if !footer.is_empty() {
        return Body::Footer(footer);
    }
    Body::Empty { text: locale.t("ui.no_items").to_owned() }
}

fn with_augment(label: &str, augment: Option<&String>, locale: Locale) -> String {
    match augment {
        Some(augment) => format!("{label} · {} {augment}", locale.t("ui.with")),
        None => label.to_owned(),
    }
}

fn picker(items: &Items, footer: Footer, locale: Locale) -> Body {
    // A chosen augment asks for this item (an upgrade, Weapon of Destiny's class item): it
    // comes before picking a build. With a finished item owned the shopping goes on without one.
    let under_way = items.path.iter().any(|row| row.owned);
    let required = items.shop.first().filter(|first| first.required || under_way).map(|first| {
        let label = locale.t(if first.required { "ui.buy_first" } else { "ui.buy_now" });
        Labeled { label: with_augment(label, first.augment.as_ref(), locale), tile: Tile::of(first).step(Step::Next) }
    });
    Body::Picker {
        required: required.map(Box::new),
        heading: locale.t("ui.pick").to_owned(),
        hint: locale.t("ui.pick_click").to_owned(),
        builds: items.builds.iter().enumerate().map(|(n, b)| build_card(n, b, locale)).collect(),
        footer,
    }
}

fn build_card(number: usize, build: &BuildOption, locale: Locale) -> BuildCard {
    let popular_fit = build.source == BuildSource::Popular && build.fits;
    let word = match build.source {
        BuildSource::Riemann => "ui.riemann_build",
        BuildSource::Popular if number == 0 => "ui.most",
        BuildSource::Popular if build.fits => "ui.fits",
        BuildSource::Popular => "ui.alt",
    };
    let tag = match build.score {
        Some(score) => format!("{} · {}", locale.t(word), locale.number(score, 2, Sign::Always)),
        None => locale.t(word).to_owned(),
    };
    let lead = if number == 0 { Tone::Gold } else { Tone::Silver };
    let items = build
        .items
        .iter()
        .enumerate()
        .map(|(i, row)| if i == 0 { Tile::of(row).ring(lead) } else { Tile::of(row).step(Step::Future) })
        .collect();
    BuildCard {
        name: build.items.first().map(|r| r.name.clone()).unwrap_or_default(),
        tag: (tag, if number == 0 || popular_fit { Tone::Gold } else { Tone::Muted }),
        starters: build.starters.iter().map(|row| Tile::of(row).coin()).collect(),
        items,
        ids: build.items.iter().map(|r| r.id.clone()).collect(),
    }
}

/// The build in buying order, each step owned, next or ahead: the Tear of the Goddess first
/// when a core item is built from it, then the Legendaries the track aims for.
fn steps(items: &Items) -> Vec<(&ItemRow, Step)> {
    let target = CORE_ITEMS.max(items.target_items);
    let next = items.shop.first().filter(|first| items.post_core || !first.variant_only);
    let owned: Vec<&ItemRow> = items.path.iter().filter(|r| r.owned).collect();
    let owned = &owned[owned.len().saturating_sub(target)..];
    let later = items
        .path
        .iter()
        .filter(|r| !r.owned && !owned.iter().any(|o| o.id == r.id) && next.is_none_or(|n| n.id != r.id));
    let core: Vec<&ItemRow> = owned.iter().copied().chain(next).chain(later).take(target).collect();

    let mut steps = Vec::with_capacity(core.len() + 1);
    let tear = items.tear.as_ref();
    if let Some(tear) = tear.filter(|_| core.iter().any(|r| r.tear)) {
        let state = if tear.owned {
            Step::Owned
        } else if next.is_some_and(|n| n.tear) {
            // Bought before the Legendary built from it.
            Step::Next
        } else {
            Step::Future
        };
        steps.push((tear, state));
    }
    let tear_next = steps.first().is_some_and(|(_, s)| *s == Step::Next);
    for row in core {
        let state = if row.owned {
            Step::Owned
        } else if next.is_some_and(|n| n.id == row.id) && !tear_next {
            Step::Next
        } else {
            Step::Future
        };
        steps.push((row, state));
    }
    steps
}

fn hero(row: &ItemRow, locale: Locale) -> Hero {
    Hero {
        label: with_augment(locale.t("ui.buy_now"), row.augment.as_ref(), locale),
        tile: Tile::of(row).step(Step::Next),
        stat: row.stats.as_ref().map(|s| (s.points.clone(), delta_tone(row, row.close_call))),
        games: row.stats.as_ref().map(|s| s.games.clone()),
        tie: row.tie_with.as_deref().map(|other| {
            let label = Labeled { label: locale.t("ui.tie_with").to_owned(), tile: Tile::of(other) };
            (label, other.stats.as_ref().map(|s| s.value.clone()))
        }),
    }
}

fn track(items: &Items, footer: Footer, locale: Locale) -> Track {
    let target = CORE_ITEMS.max(items.target_items);
    let steps = steps(items);
    let owned = steps.iter().filter(|(r, s)| *s == Step::Owned && r.id != TEAR_ID).count();
    let next = if items.complete {
        None
    } else {
        steps.iter().find(|(_, s)| *s == Step::Next).map(|(r, _)| *r).or(items.shop.first())
    };
    let tear_next = next.filter(|n| n.id == TEAR_ID).map(|tear| {
        let built = steps.iter().find(|(r, _)| r.tear && !r.owned);
        let label = match built {
            Some((row, _)) => format!("{} · {} {}", locale.t("ui.next"), locale.t("ui.before"), row.name),
            None => locale.t("ui.next").to_owned(),
        };
        (label, tear.name.clone())
    });
    let (heading_key, heading_tone) = match (items.complete, items.post_core) {
        (true, _) => ("ui.complete", Tone::Gold),
        (false, true) => ("ui.post_core", Tone::Gold),
        (false, false) => ("ui.core", Tone::Muted),
    };
    let legendaries = steps.iter().filter(|(r, _)| r.id != TEAR_ID).count();
    Track {
        hero: next.filter(|n| n.id != TEAR_ID).map(|n| hero(n, locale)),
        heading: (locale.t(heading_key).to_owned(), heading_tone),
        count: format!("{owned}/{target}"),
        target,
        steps: steps
            .iter()
            .map(|(row, step)| {
                let mut tile = Tile::of(row).step(*step);
                if *step == Step::Future && !tile.coin && !row.tear && tile.reason.is_empty() {
                    tile.reason = locale
                        .t(if items.selected_build.is_some() { "graph.route" } else { "graph.planned" })
                        .to_owned();
                }
                if row.tear && *step == Step::Future && tile.reason.is_empty() {
                    tile.reason = locale.t("graph.from_tear").to_owned();
                }
                tile
            })
            .collect(),
        open_slots: target.saturating_sub(legendaries),
        tear_for: steps.iter().find(|(r, _)| r.tear && !r.owned).map(|(r, _)| r.name.clone()),
        tear_next,
        swaps: (!items.swaps.is_empty()).then(|| swaps(&items.swaps, locale)),
        footer,
    }
}

fn swaps(swaps: &[SellSwap], locale: Locale) -> ((String, Tone), Vec<SwapRow>) {
    let anti = swaps.iter().any(|s| s.trigger == SwapTrigger::AntiSynergy);
    let heading = (locale.t("ui.reanalyze").to_owned(), if anti { Tone::Down } else { Tone::Gold });
    let rows = swaps
        .iter()
        .take(SWAPS)
        .map(|swap| {
            let anti = swap.trigger == SwapTrigger::AntiSynergy;
            let cost = if swap.affordable { format!("✓ {}g", swap.net_gold) } else { format!("{}g", swap.net_gold) };
            let tone = match (swap.affordable, anti) {
                (true, _) => Tone::Up,
                (false, true) => Tone::Down,
                (false, false) => Tone::Muted,
            };
            SwapRow {
                sell: Tile::of(&swap.sell).ring(if anti { Tone::Down } else { Tone::Silver }),
                buy: Tile::of(&swap.buy).ring(if swap.affordable { Tone::Up } else { Tone::Gold }),
                headline: format!("{} {} → {}", locale.t("ui.sell"), swap.sell.name, swap.buy.name),
                detail: (format!("{} · {} · {cost}", swap.reason, swap.gain), tone),
                ready: swap.affordable,
            }
        })
        .collect();
    (heading, rows)
}
