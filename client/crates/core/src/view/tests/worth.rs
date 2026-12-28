//! What the backend says of an item or a card, written in the points the player reads. The catalog
//! is the recorded one, with the game's own prices and icons.

use std::sync::{Arc, LazyLock};

use crate::{
    api::{
        AugmentMetrics, AugmentRecommendation, Corroboration, CorroborationStatus, EntityKind, Evidence, ItemMetrics,
        ItemPivot, ItemRecommendation, LiveMapping, PowerReason, Reason, Score, TrioMatch,
    },
    testing::fixture,
};

const PRICES: [(&str, u32); 26] = [
    ("actualizer", 2800),
    ("archangel_s_staff", 2900),
    ("berserker_s_greaves", 1100),
    ("bloodthirster", 3400),
    ("death_s_dance", 3300),
    ("hexoptics_c44", 2800),
    ("infinity_edge", 3500),
    ("lord_dominik_s_regards", 3300),
    ("mercury_s_treads", 1250),
    ("mortal_reminder", 3000),
    ("plated_steelcaps", 1200),
    ("rabadon_s_deathcap", 3500),
    ("rod_of_ages", 2600),
    ("runaan_s_hurricane", 2650),
    ("sorcerer_s_shoes", 1100),
    ("tear_of_the_goddess", 400),
    ("the_collector", 3000),
    ("void_staff", 3000),
    ("winter_s_approach", 2400),
    ("yun_tal_wildarrows", 3000),
    ("b_f_sword", 1300),
    ("pickaxe", 875),
    ("cloak_of_agility", 600),
    ("lost_chapter", 1200),
    ("fiendish_codex", 850),
    ("giant_s_belt", 900),
];
const RECIPES: [(&str, [&str; 3]); 3] = [
    ("archangel_s_staff", ["tear_of_the_goddess", "lost_chapter", "fiendish_codex"]),
    ("infinity_edge", ["b_f_sword", "pickaxe", "cloak_of_agility"]),
    ("winter_s_approach", ["tear_of_the_goddess", "giant_s_belt", "kindlegem"]),
];

const MAYHEM_AUGMENTS: &str =
    "https://raw.communitydragon.org/16.24/plugins/rcp-be-lol-game-data/global/default/assets/ux/kiwi/augments/icons";

/// The recorded Arena catalog, the one that knows the icons of augments and champions.
pub static ARENA: LazyLock<Arc<LiveMapping>> = LazyLock::new(|| {
    let mut catalog: LiveMapping = fixture("live_mapping_arena");
    // The recording lacks the components of what these rounds suggest.
    catalog.items.insert(3057, "sheen".into());
    catalog.item_classes.insert("sheen".into(), crate::api::ItemClass::Component);
    catalog.item_prices.insert("sheen".into(), 900);
    catalog.item_components.insert("trinity_force".into(), vec!["sheen".into()]);
    Arc::new(catalog)
});

pub static MAYHEM: LazyLock<LiveMapping> = LazyLock::new(|| {
    let mut catalog: LiveMapping = fixture("live_mapping_aram_mayhem");
    catalog.champion_names.clone_from(&ARENA.champion_names);
    catalog.champion_icons.clone_from(&ARENA.champion_icons);
    catalog.augment_icons.clone_from(&ARENA.augment_icons);
    // Only in this mode, so not in the Arena catalog.
    catalog.augment_icons.insert("big_shot".into(), format!("{}/bigshot_large.png", MAYHEM_AUGMENTS));
    catalog.item_prices = PRICES.iter().map(|(id, price)| ((*id).into(), *price)).collect();
    catalog.item_components =
        RECIPES.iter().map(|(id, parts)| ((*id).into(), parts.iter().map(|part| (*part).into()).collect())).collect();
    catalog
});

/// Near an even match, a point of win rate in the backend's scale.
pub fn logit(points: f64) -> f64 {
    points / 25.0
}

/// What the backend says of an item or a card.
#[derive(Debug, Clone, Copy)]
pub struct Worth {
    pub id: &'static str,
    pub games: u32,
    /// From its games alone, and how far from it nine estimates in ten fall.
    pub seen: f64,
    pub reach: f64,
    /// What it works with, in points and percents of damage: an item, an augment, or one of
    /// `own`, `together`, `enemies` and `counted`.
    pub with: &'static [(&'static str, f64, f64)],
    /// The chance of being better than the next.
    pub over: Option<f64>,
    pub evidence: Evidence,
    /// The augment that lifts the item, and whether it works only with it.
    pub lifted: Option<(&'static str, bool)>,
    /// The adaptive force that crit above 100% turns into.
    pub adaptive: f64,
    pub trap: bool,
    /// Its place among the champion's augments.
    pub place: Option<u32>,
    /// The shop with the card: each item, its points, and whether the card works only with it.
    pub shop: &'static [(&'static str, f64, bool)],
    pub trio: Option<Trio>,
}

#[derive(Debug, Clone, Copy)]
pub struct Trio {
    pub partners: [&'static str; 2],
    pub missing: &'static [&'static str],
    pub games: u32,
    pub rate: f64,
    pub excess: f64,
}

pub const PLAIN: Worth = Worth {
    id: "",
    games: 0,
    seen: 0.0,
    reach: 0.0,
    with: &[],
    over: None,
    evidence: Evidence::Slot,
    lifted: None,
    adaptive: 0.0,
    trap: false,
    place: None,
    shop: &[],
    trio: None,
};

impl Worth {
    pub fn total(&self) -> f64 {
        self.seen + self.with.iter().map(|(_, win, _)| win).sum::<f64>()
    }

    fn score(&self) -> Score {
        let kind = |id: &str| {
            if MAYHEM.augment_names.contains_key(id) { EntityKind::Augment } else { EntityKind::Item }
        };
        let codes = |id: &str| match id {
            "own" => ("own_mechanics", "own_power", None),
            "together" => ("higher_order_mechanics", "higher_order_power", None),
            "enemies" => ("enemy_mechanics", "enemy_power", None),
            "counted" => ("reference_context", "reference_context", None),
            _ => ("mechanics_with", "power_with", Some((id.to_owned(), kind(id)))),
        };
        let cause = |(id, win, _): &(&str, f64, f64)| {
            let (code, _, related) = codes(id);
            Reason {
                code: code.into(),
                message: "the backend's own words".into(),
                delta_logit: logit(*win),
                related_kind: related.as_ref().map(|(_, kind)| *kind),
                related_id: related.map(|(id, _)| id),
            }
        };
        let power = |(id, _, damage): &(&str, f64, f64)| {
            let (_, code, related) = codes(id);
            PowerReason {
                code: code.into(),
                delta_power: damage / 100.0,
                related_kind: related.as_ref().map(|(_, kind)| *kind),
                related_id: related.map(|(id, _)| id),
            }
        };
        let total = self.total();
        Score {
            composite_score: logit(total),
            association_mean_logit: logit(self.seen),
            association_ci_90_logit: (logit(self.seen - self.reach), logit(self.seen + self.reach)),
            mechanistic_delta_logit: logit(total - self.seen),
            sensitivity_envelope_logit: (logit(total - self.reach - 1.5), logit(total + self.reach + 1.5)),
            win_probability_over_next: self.over,
            is_popular_trap: self.trap,
            effective_sample_size: f64::from(self.games),
            corroboration: Corroboration {
                secondary_sources_checked: 0,
                max_source_disagreement_logit: None,
                status: CorroborationStatus::NoSecondary,
            },
            reasons: self.with.iter().map(cause).collect(),
            power_score: Some(self.with.iter().map(|(_, _, damage)| damage / 100.0).sum()),
            power_complete: Some(true),
            power_reasons: self.with.iter().filter(|(.., damage)| *damage != 0.0).map(power).collect(),
        }
    }

    pub fn item(&self) -> ItemRecommendation {
        let adaptive = (self.adaptive > 0.0).then(|| ("adaptive_force".to_owned(), self.adaptive));
        ItemRecommendation {
            item_id: self.id.into(),
            display_name: String::new(),
            evidence: Some(self.evidence),
            pivot_reason_code: None,
            score: self.score(),
            physical_metrics: ItemMetrics {
                converted_overflow_stats: adaptive.into_iter().collect(),
                ..ItemMetrics::default()
            },
            augment_id: self.lifted.map(|(augment, _)| augment.into()),
            required_by_augment: self.lifted.is_some_and(|(_, asked)| asked),
            warnings: Vec::new(),
        }
    }

    pub fn card(&self, locale: &str) -> AugmentRecommendation {
        AugmentRecommendation {
            canonical_id: self.id.into(),
            display_name: MAYHEM.augment_name(self.id, locale),
            score: self.score(),
            physical_metrics: AugmentMetrics::default(),
            top_item_pivots: self
                .shop
                .iter()
                .map(|(item, points, asked)| ItemPivot {
                    item_id: (*item).into(),
                    composite_score: Some(logit(*points)),
                    reason_codes: if *asked { vec!["required_by_augment".into()] } else { Vec::new() },
                })
                .collect(),
            trio_matches: self
                .trio
                .iter()
                .map(|trio| TrioMatch {
                    partner_augment_ids: trio.partners.map(String::from).to_vec(),
                    missing_augment_ids: trio.missing.iter().map(|id| (*id).into()).collect(),
                    completed: trio.missing.is_empty(),
                    games: trio.games,
                    win_rate: trio.rate,
                    shrunk_excess_logit: Some(logit(trio.excess)),
                })
                .collect(),
            champion_rank: self.place,
            champion_rank_total: self.place.map(|_| 106),
        }
    }
}
