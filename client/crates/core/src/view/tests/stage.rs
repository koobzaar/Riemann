//! A backend made up for one moment of an ARAM: Mayhem match.

use std::sync::{Arc, atomic::AtomicU64};

use super::{
    super::{Around, DesignRect, Lead, View, compose},
    worth::{MAYHEM, Worth, logit},
};
use crate::{
    analysis::{Analysis, Analyzer, Catalog, Work, WorkCard, WorkOffer},
    api::{
        AugmentsRequest, AugmentsResponse, BuildFilter, BuildSource, CoreBuildOption, DamageType, DefenseEnemy,
        DefenseMatchup, Evidence, GameMode, Health, ItemPool, ItemsRequest, ItemsResponse, LiveMapping, MatchupBoot,
        MatchupReason, PlannedStep, PlayerStats, ResolveRequest, Resolved, SellSuggestion, SwapTrigger,
    },
    game::{Match, Other},
    i18n::Locale,
    rules::DisplayState,
    source::{Backend, SourceError},
    testing::Reader,
};

#[derive(Debug, Clone, Copy)]
pub struct Build {
    pub items: [&'static str; 3],
    pub games: u32,
    pub points: f64,
    pub fits: bool,
    pub source: BuildSource,
}

#[derive(Debug, Clone, Copy)]
pub struct Selling {
    pub sell: &'static str,
    pub buy: Worth,
    pub trigger: SwapTrigger,
    /// What the exchange adds.
    pub net: f64,
}

/// One moment of an ARAM: Mayhem match, and what the backend answers in it.
#[derive(Debug, Clone, Copy)]
pub struct Moment {
    pub champion: &'static str,
    pub bag: &'static [&'static str],
    pub chosen: &'static [&'static str],
    pub gold: u32,
    /// Best first.
    pub shop: &'static [Worth],
    pub plan: &'static [&'static str],
    pub past_core: bool,
    pub boots: &'static [Worth],
    pub matchup_boot: Option<(&'static str, MatchupReason, u32)>,
    pub builds: &'static [Build],
    pub selected: &'static [&'static str],
    pub refused: &'static [&'static str],
    pub sale: Option<Selling>,
    /// The cards on offer, left to right; `None` for one nobody could read.
    pub cards: &'static [Option<Worth>],
    pub armor: (f64, f64),
    pub lead: Lead<'static>,
    pub around: Around,
}

pub const NOTHING: Moment = Moment {
    champion: "jinx",
    bag: &[],
    chosen: &[],
    gold: 0,
    shop: &[],
    plan: &[],
    past_core: false,
    boots: &[],
    matchup_boot: None,
    builds: &[],
    selected: &[],
    refused: &[],
    sale: None,
    cards: &[],
    armor: (78.0, 61.0),
    lead: Lead { wanted: None, replaced: None },
    around: Around {
        minimized: false,
        outdated: false,
        released: false,
        news: false,
        given_up: false,
        gold: 0,
        silence: None,
    },
};

/// Where the cards are on a 16:9 screen.
pub fn cards(count: usize) -> Vec<DesignRect> {
    let left = if count == 4 { 246.0 } else { 429.0 };
    (0..count)
        .map(|index| left + 369.0 * index as f64)
        .map(|left| DesignRect { left, top: 193.0, right: left + 324.0, bottom: 719.0 })
        .collect()
}

impl Moment {
    fn bag_numbers(&self) -> Vec<u32> {
        let number = |id: &&str| {
            let known = MAYHEM.items.iter().filter(|(_, item)| item.as_str() == *id).map(|(number, _)| *number);
            known.min().unwrap_or_else(|| panic!("{id} is an item of the game"))
        };
        self.bag.iter().map(number).collect()
    }

    pub fn analysis(&self, locale: Locale) -> Analysis {
        let work = Work {
            revision: 1,
            arena: None,
            game: Match {
                mode: GameMode::AramMayhem,
                arena: None,
                called: std::collections::BTreeMap::new(),
                alias: self.champion.into(),
                champion: self.champion.into(),
                items: self.bag_numbers(),
                crit: None,
                clock: 700.0,
                is_dead: !self.around.minimized,
                gold: f64::from(self.gold),
                enemies: Some(vec![Other { alias: "leona".into(), items: Vec::new() }]),
                allies: None,
                stats: Some(PlayerStats {
                    armor: self.armor.0,
                    magic_resist: 45.0,
                    max_health: 2300.0,
                    basic_attack: None,
                }),
            },
            offer: (!self.cards.is_empty()).then(|| WorkOffer {
                cards: self
                    .cards
                    .iter()
                    .map(|card| match card {
                        Some(card) => WorkCard::Known(card.id.into(), MAYHEM.augment_name(card.id, locale.backend())),
                        None => WorkCard::Refused("Coragern do Colo".into()),
                    })
                    .collect(),
                removal: false,
            }),
            locale,
            reading: locale,
            chosen: self.chosen.iter().map(|id| (*id).into()).collect(),
            binding: None,
            display: DisplayState::Shop,
            selected_core_build: (!self.selected.is_empty()).then(|| named(self.selected)),
        };
        let analyzer = Analyzer {
            backend: Arc::new(Stage(*self)),
            reader: Arc::new(Reader::default()),
            catalog: Arc::new(Catalog::default()),
            last_items: Arc::default(),
            last_decision: Arc::default(),
            revision: Arc::new(AtomicU64::new(1)),
        };
        analyzer.run(&work).expect("the made-up backend answers")
    }

    pub fn view(&self, locale: Locale) -> View {
        let on_screen: Vec<(DesignRect, bool)> = cards(self.cards.len()).into_iter().map(|card| (card, true)).collect();
        self.view_with(&on_screen, locale)
    }

    pub fn view_with(&self, on_screen: &[(DesignRect, bool)], locale: Locale) -> View {
        self.view_of(&self.analysis(locale), on_screen, locale)
    }

    /// With an `analysis` that may be of another moment.
    pub fn view_of(&self, analysis: &Analysis, on_screen: &[(DesignRect, bool)], locale: Locale) -> View {
        let around = Around { gold: self.gold, ..self.around };
        compose(Some(analysis), on_screen, self.lead, around, &self.bag_numbers(), locale)
    }
}

fn named(ids: &[&str]) -> Vec<String> {
    ids.iter().map(|id| (*id).into()).collect()
}

struct Stage(Moment);

impl Stage {
    fn defense(&self) -> DefenseMatchup {
        let enemy = |id: &str, damage_type, armor_pen_pct, lethality| DefenseEnemy {
            champion_id: id.into(),
            display_name: MAYHEM.champion_names[id].clone(),
            damage_type,
            armor_pen_pct,
            lethality,
            magic_pen_pct: 0.0,
            magic_pen_flat: 0.0,
        };
        DefenseMatchup {
            value_health: 1.0,
            value_armor: 1.6,
            value_mr: 0.7,
            physical_share: 0.72,
            effective_armor: self.0.armor.1,
            effective_mr: 45.0,
            enemies: vec![
                enemy("caitlyn", DamageType::Physical, 0.35, 0.0),
                enemy("ashe", DamageType::Physical, 0.0, 0.0),
                enemy("zed", DamageType::Physical, 0.0, 18.0),
                enemy("lux", DamageType::Magic, 0.0, 0.0),
                enemy("leona", DamageType::Magic, 0.0, 0.0),
            ],
        }
    }

    fn shop(&self) -> ItemsResponse {
        let moment = &self.0;
        let build = |build: &Build| CoreBuildOption {
            item_ids: build.items.map(String::from).to_vec(),
            starter_item_ids: if build.items.contains(&"archangel_s_staff") {
                vec!["tear_of_the_goddess".into()]
            } else {
                Vec::new()
            },
            games: build.games,
            fits_chosen_augments: build.fits,
            source: build.source,
            total_score: Some(logit(build.points)),
        };
        let of = |source| moment.builds.iter().filter(move |build| build.source == source).map(build);
        let sold = moment.sale.iter().map(|sale| sale.buy.item());
        let owned = moment.bag.iter().filter(|id| MAYHEM.is_legendary(id)).count();
        ItemsResponse {
            snapshot_id: MAYHEM.snapshot_id.clone(),
            warnings: if moment.past_core { vec!["post_core_inference".into()] } else { Vec::new() },
            recommendations: moment.shop.iter().map(Worth::item).chain(sold).collect(),
            planned_path: moment
                .plan
                .iter()
                .enumerate()
                .map(|(index, id)| PlannedStep {
                    evidence: Some(Evidence::Slot),
                    slot_index: (owned + index) as u32 + 1,
                    item_id: (*id).into(),
                })
                .collect(),
            core_builds: of(BuildSource::Popular).collect(),
            riemann_build: of(BuildSource::Riemann).next(),
            build_filter: if moment.builds.is_empty() { BuildFilter::Matched } else { BuildFilter::None },
            selected_core_build_active: (!moment.selected.is_empty()).then_some(true),
            refused_core_items: named(moment.refused),
            matchup_boot: None,
            defense: Some(self.defense()),
            sell_suggestions: moment
                .sale
                .iter()
                .map(|sale| SellSuggestion {
                    sell_item_id: sale.sell.into(),
                    buy_item_id: sale.buy.id.into(),
                    trigger: sale.trigger,
                    replacement_score: None,
                    score_gain: logit(sale.net),
                    net_gold_cost: 0,
                })
                .collect(),
        }
    }

    fn boots(&self) -> ItemsResponse {
        ItemsResponse {
            recommendations: self.0.boots.iter().map(Worth::item).collect(),
            matchup_boot: self.0.matchup_boot.map(|(id, reason_code, count)| MatchupBoot {
                item_id: id.into(),
                reason_code,
                count,
            }),
            ..Self(NOTHING).shop()
        }
    }
}

impl Backend for Stage {
    fn arena(&self, _: &crate::arena::Request) -> Result<crate::arena::Decision, SourceError> {
        Err(SourceError::Unavailable("a Mayhem match".into()))
    }

    fn health(&self) -> Result<Health, SourceError> {
        Ok(Health { snapshot_id: Some(MAYHEM.snapshot_id.clone()), catalog_patch: None })
    }

    fn mapping(&self, _: GameMode) -> Result<LiveMapping, SourceError> {
        Ok(MAYHEM.clone())
    }

    fn resolve_augment(&self, _: &ResolveRequest<'_>) -> Result<Resolved, SourceError> {
        Err(SourceError::Unavailable("every title is known".into()))
    }

    fn items(&self, request: &ItemsRequest<'_>) -> Result<ItemsResponse, SourceError> {
        Ok(match request.item_pool {
            ItemPool::Boots => self.boots(),
            ItemPool::Shop | ItemPool::All => self.shop(),
        })
    }

    fn augments(&self, request: &AugmentsRequest<'_>) -> Result<AugmentsResponse, SourceError> {
        let mut cards: Vec<&Worth> = self.0.cards.iter().flatten().collect();
        cards.sort_by(|a, b| b.total().total_cmp(&a.total()));
        Ok(AugmentsResponse {
            snapshot_id: MAYHEM.snapshot_id.clone(),
            unresolved_inputs: Vec::new(),
            recommendations: cards.into_iter().map(|card| card.card(&request.context.locale)).collect(),
        })
    }
}
