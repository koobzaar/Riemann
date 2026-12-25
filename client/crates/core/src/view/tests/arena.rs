//! The situations of an Arena match. The numbers are examples: they come from no game.

use std::collections::BTreeMap;

use super::{
    super::{Around, DesignRect, Lead, View, compose},
    worth::ARENA,
};
use crate::{
    analysis::Analysis,
    arena::{
        Action, ChampionStats, Choice, Decision, History, Kind, Phase, Player, Request, ResultData, Route, Run, Stats,
        Threat, board::Held, hud::Knowledge,
    },
    i18n::Locale,
};

#[derive(Debug, Clone, Copy)]
pub struct Pick {
    pub id: &'static str,
    pub action: Action,
    pub reason: &'static str,
    pub points: f64,
    /// Percents.
    pub damage: f64,
    pub health: f64,
    pub cost: u32,
    pub games: u32,
    pub rate: Option<f64>,
    /// Points of top 4 above its peers, from its games alone.
    pub observed: Option<f64>,
    pub level: Option<u8>,
    /// What is sold for it, the gold it gives back and the gold it loses.
    pub sell: Option<(&'static str, u32, u32)>,
}

const BUY: Pick = Pick {
    id: "",
    action: Action::Buy,
    reason: "damage",
    points: 0.0,
    damage: 0.0,
    health: 0.0,
    cost: 2500,
    games: 0,
    rate: None,
    observed: None,
    level: None,
    sell: None,
};

impl Pick {
    fn choice(&self, index: Option<usize>, locale: Locale) -> Choice {
        let language = locale.backend();
        let augment = matches!(self.action, Action::New | Action::Upgrade);
        Choice {
            id: self.id.into(),
            name: if augment { ARENA.augment_name(self.id, language) } else { ARENA.item_name(self.id, language) },
            index,
            level: self.level,
            rarity: None,
            action: self.action,
            reason: self.reason.into(),
            score: self.points,
            ehp_pct: self.health,
            damage_pct: self.damage,
            stats: BTreeMap::new(),
            bonus: None,
            cost: self.cost,
            sell: self.sell.map(|(id, ..)| id.into()),
            refund: self.sell.map_or(0, |(_, refund, _)| refund),
            loss: self.sell.map_or(0, |(.., loss)| loss),
            top4: Some(self.points),
            observed: self.observed,
            rate: self.rate,
            games: self.games,
            basis: Some(if self.observed.is_some() { "empirical" } else { "power" }.into()),
            avg_place: self.rate.map(|rate| 5.5 - 4.0 * rate),
            first_place: self.rate.map(|rate| rate * 0.36),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Moment {
    pub bag: &'static [&'static str],
    pub gold: u32,
    pub phase: Phase,
    pub shop: &'static [Pick],
    pub next_buy: Option<Pick>,
    pub swap: Option<Pick>,
    pub boots: Option<Pick>,
    /// The anvils bought on a run of nothing else, and what the Shardholder adds.
    pub anvils: Option<(u32, f64)>,
    /// How likely the next team is.
    pub likely: f64,
    pub heals: f64,
    pub cuts_healing: f64,
    /// Best first, each with where it is on screen.
    pub cards: &'static [(usize, Pick)],
    /// What a new roll gives on average.
    pub reroll: Option<f64>,
    pub around: Around,
}

const TRINITY: Pick = Pick {
    id: "trinity_force",
    reason: "spellblade",
    points: 5.4,
    damage: 38.0,
    health: 12.0,
    games: 2140,
    rate: Some(0.61),
    ..BUY
};
pub const CLEAVER: Pick =
    Pick { id: "black_cleaver", points: 4.1, damage: 27.0, health: 15.0, games: 1875, rate: Some(0.57), ..BUY };
const CHAINSWORD: Pick = Pick {
    id: "chempunk_chainsword",
    reason: "anti_heal",
    points: 3.6,
    damage: 19.0,
    health: 14.0,
    games: 940,
    rate: Some(0.56),
    ..BUY
};
const SUNFIRE: Pick = Pick {
    id: "sunfire_aegis",
    reason: "burn",
    points: 2.2,
    damage: 8.0,
    health: 31.0,
    games: 610,
    rate: Some(0.52),
    ..BUY
};
const STEELCAPS: Pick = Pick {
    id: "plated_steelcaps",
    reason: "observed_high",
    points: 2.3,
    health: 11.0,
    cost: 500,
    games: 3080,
    rate: Some(0.55),
    observed: Some(2.0),
    ..BUY
};

pub const SAVING: Moment = Moment {
    bag: &["guardian_s_hammer"],
    gold: 1950,
    phase: Phase::Preparation,
    shop: &[],
    next_buy: Some(TRINITY),
    swap: None,
    boots: Some(STEELCAPS),
    anvils: None,
    likely: 0.65,
    heals: 0.62,
    cuts_healing: 0.0,
    cards: &[],
    reroll: None,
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

const CARD: Pick = Pick { action: Action::New, cost: 0, ..BUY };
const GOLIATH: Pick = Pick {
    id: "goliath",
    action: Action::Upgrade,
    level: Some(2),
    points: 2.4,
    damage: 14.0,
    health: 22.0,
    games: 3667,
    rate: Some(0.56),
    observed: Some(1.9),
    ..CARD
};
const PUNCH: Pick = Pick {
    id: "mystic_punch",
    points: -2.4,
    damage: 3.0,
    games: 1098,
    rate: Some(0.47),
    observed: Some(-2.6),
    reason: "observed_low",
    ..CARD
};

pub const ALL: [(&str, Moment); 9] = [
    ("arena_saving", SAVING),
    ("arena_ready", Moment { gold: 2600, shop: &[TRINITY, CLEAVER, SUNFIRE], next_buy: None, likely: 1.0, ..SAVING }),
    (
        "arena_fight",
        Moment {
            phase: Phase::Combat,
            next_buy: None,
            boots: None,
            around: Around { minimized: true, ..SAVING.around },
            ..SAVING
        },
    ),
    (
        "arena_swap",
        Moment {
            bag: &["trinity_force", "black_cleaver", "sunfire_aegis", "plated_steelcaps"],
            gold: 1900,
            next_buy: None,
            swap: Some(Pick {
                points: 2.1,
                action: Action::Swap,
                sell: Some(("sunfire_aegis", 1750, 750)),
                ..CHAINSWORD
            }),
            boots: None,
            cuts_healing: 0.33,
            ..SAVING
        },
    ),
    (
        "arena_anvils",
        Moment { bag: &["plated_steelcaps"], gold: 900, next_buy: None, boots: None, anvils: Some((4, 0.0)), ..SAVING },
    ),
    (
        "arena_shardholder",
        Moment {
            bag: &["plated_steelcaps"],
            gold: 200,
            next_buy: None,
            boots: None,
            anvils: Some((12, 0.4)),
            ..SAVING
        },
    ),
    (
        "arena_upgrade",
        Moment {
            next_buy: None,
            boots: None,
            cards: &[
                (0, GOLIATH),
                (
                    1,
                    Pick {
                        id: "courage_of_the_colossus",
                        reason: "ehp_health",
                        points: 0.3,
                        damage: 5.0,
                        health: 9.0,
                        games: 1204,
                        rate: Some(0.51),
                        observed: Some(0.2),
                        ..CARD
                    },
                ),
                (2, PUNCH),
            ],
            ..SAVING
        },
    ),
    (
        "arena_tie",
        Moment {
            next_buy: None,
            boots: None,
            cards: &[
                (2, GOLIATH),
                (0, Pick { id: "jeweled_gauntlet", reason: "expected_crit", points: 2.1, damage: 17.0, ..CARD }),
                (1, PUNCH),
            ],
            ..SAVING
        },
    ),
    (
        "arena_reroll",
        Moment {
            next_buy: None,
            boots: None,
            cards: &[
                (1, Pick { id: "jeweled_gauntlet", reason: "expected_crit", points: -0.6, damage: 4.0, ..CARD }),
                (2, Pick { id: "mind_to_matter", reason: "utility", points: -1.3, damage: 1.0, ..CARD }),
                (0, PUNCH),
            ],
            reroll: Some(2.3),
            ..SAVING
        },
    ),
];

const TEAMS: [(&str, [&str; 3]); 6] = [
    ("wolf", ["jax", "lux", "leona"]),
    ("krug", ["kaisa", "tristana", "ashe"]),
    ("sentinel", ["zed", "caitlyn", "braum"]),
    ("scuttle", ["riven", "ryze", "volibear"]),
    ("minion", ["jinx", "annie", "olaf"]),
    ("raptor", ["ahri", "akali", "galio"]),
];

impl Moment {
    fn request(&self, locale: Locale) -> Request {
        let number = |id: &str| {
            let numbers = ARENA.items.iter().filter(|(_, item)| item.as_str() == id).map(|(number, _)| *number);
            numbers.min().unwrap_or_else(|| panic!("{id} is an item of the Arena"))
        };
        let holding = |champion: &str| match champion {
            "jax" => self.bag.iter().map(|id| number(id)).collect(),
            "kaisa" => vec![number("yun_tal_wildarrows"), number("runaan_s_hurricane")],
            "tristana" => vec![number("infinity_edge")],
            "ashe" => vec![number("the_collector")],
            _ => Vec::new(),
        };
        let player = |team: &str, champion: &str| Player {
            champion: champion.into(),
            team: Some(team.into()),
            level: 9,
            kills: 0,
            deaths: 0,
            assists: 0,
            items: holding(champion),
            augments: BTreeMap::new(),
        };
        Request {
            players: TEAMS.iter().flat_map(|(team, three)| three.map(|champion| player(team, champion))).collect(),
            active_index: 0,
            stats: Stats {
                max_health: 2400.0,
                current_health: None,
                armor: 90.0,
                magic_resist: 50.0,
                attack_damage: 180.0,
                ability_power: 0.0,
                attack_speed: 1.1,
                ability_haste: 20.0,
                lethality: 0.0,
                armor_pen_pct: 0.0,
                magic_pen_flat: 0.0,
                magic_pen_pct: 0.0,
                crit_chance: 0.0,
                crit_damage: 1.75,
            },
            gold: f64::from(self.gold),
            phase: self.phase,
            round: 4,
            next_team: Some("krug".into()),
            team_health: TEAMS.iter().map(|(team, _)| ((*team).into(), 60)).collect(),
            augments: [("goliath".to_owned(), 1)].into(),
            history: History::default(),
            offer: None,
            rerolls: None,
            locale: locale.backend(),
        }
    }

    pub fn decision(&self, locale: Locale) -> Decision {
        let others = (1.0 - self.likely) / (TEAMS.len() - 2) as f64;
        let weight = |team: &str| if team == "krug" { self.likely } else { others };
        let opponents = TEAMS.iter().skip(1).map(|(team, _)| ((*team).to_owned(), weight(team)));
        let choice = |pick: &Pick| pick.choice(None, locale);
        Decision {
            snapshot_id: ARENA.snapshot_id.clone(),
            phase: self.phase,
            round: 4,
            kind: (!self.cards.is_empty()).then_some(Kind::Augment),
            ranked: self.cards.iter().map(|(at, pick)| pick.choice(Some(*at), locale)).collect(),
            unreadable: Vec::new(),
            reroll: self.reroll.is_some(),
            reroll_bar: self.reroll,
            reroll_others: None,
            shop: self.shop.iter().map(choice).collect(),
            swap: self.swap.as_ref().map(choice),
            next_buy: self.next_buy.as_ref().map(choice),
            boots: self.boots.as_ref().map(choice),
            route: Some(Route {
                items: ["trinity_force", "black_cleaver", "chempunk_chainsword"].map(String::from).to_vec(),
                games: 118,
                top4: Some(0.68),
                avg_place: Some(2.7),
            }),
            champion: Some(ChampionStats { avg_place: 3.3, first_place: 0.19, top4: 0.55, pick: 0.14, ban: 0.11 }),
            run: Run {
                active: self.anvils.is_some(),
                eligible: self.anvils.is_some_and(|(bought, _)| bought >= 10),
                purchased_anvils: self.anvils.map_or(0, |(bought, _)| bought),
                shardholder: self.anvils.map_or(0.0, |(_, adds)| adds),
                anvil_cost: 750,
            },
            threat: Threat {
                next_team: Some("krug".into()),
                weights: opponents.filter(|(_, weight)| *weight > 0.0).collect(),
                physical: 0.78,
                magic: 0.18,
                true_damage: 0.04,
                sustain: self.heals,
                anti_heal: self.cuts_healing,
                lethality: 0.0,
                magic_pen_flat: 0.0,
                armor_pen_pct: 0.12,
                magic_pen_pct: 0.0,
                uncertain: false,
            },
        }
    }

    pub fn view(&self, locale: Locale) -> View {
        self.view_of(self.decision(locale), locale)
    }

    pub fn view_of(&self, decision: Decision, locale: Locale) -> View {
        let held = |id: &str, level| Held { ids: vec![id.into()], level };
        let knowledge = Knowledge {
            held: [
                ("kaisa".to_owned(), vec![held("goliath", 2)]),
                ("tristana".to_owned(), vec![held("mystic_punch", 1), held("shrink_ray", 1)]),
            ]
            .into(),
            ..Knowledge::default()
        };
        let analysis = Analysis {
            revision: 1,
            catalog: ARENA.clone(),
            locale,
            champions: std::collections::BTreeMap::new(),
            arena: Some(Box::new(ResultData { request: self.request(locale), decision, knowledge })),
            offered: None,
            items: None,
            chosen: Vec::new(),
        };
        let at = |index: usize| 445.0 + 354.5 * index as f64;
        let cards: Vec<(DesignRect, bool)> = (0..self.cards.len())
            .map(|index| DesignRect { left: at(index), top: 180.0, right: at(index) + 320.0, bottom: 708.0 })
            .map(|card| (card, true))
            .collect();
        compose(Some(&analysis), &cards, Lead::default(), Around { gold: self.gold, ..self.around }, locale)
    }
}
