//! The situations of an ARAM: Mayhem match. The numbers are examples: they come from no game.

use super::{
    super::{Around, Lead, Silence},
    stage::{Build, Moment, NOTHING, Selling},
    worth::{PLAIN, Trio, Worth},
};
use crate::api::{BuildSource, MatchupReason, SwapTrigger};

pub const INFINITY_EDGE: Worth = Worth {
    id: "infinity_edge",
    games: 214,
    seen: 0.6,
    reach: 4.7,
    over: Some(0.64),
    adaptive: 18.0,
    with: &[
        ("big_shot", 3.9, 12.0),
        ("it_s_critical", 1.8, 24.0),
        ("own", 0.8, 71.0),
        ("yun_tal_wildarrows", 0.5, 41.0),
        ("together", 0.4, 36.0),
        ("counted", -1.7, 0.0),
    ],
    ..PLAIN
};
pub const COLLECTOR: Worth = Worth {
    id: "the_collector",
    games: 158,
    seen: 0.5,
    reach: 4.4,
    over: Some(0.63),
    with: &[
        ("big_shot", 3.4, 26.0),
        ("it_s_critical", 0.9, 16.0),
        ("own", 0.7, 49.0),
        ("yun_tal_wildarrows", 0.4, 24.0),
        ("together", 0.3, 18.0),
        ("counted", -1.5, 0.0),
    ],
    ..PLAIN
};
pub const RUNAAN: Worth = Worth {
    id: "runaan_s_hurricane",
    games: 391,
    seen: 0.9,
    reach: 4.1,
    over: Some(0.58),
    with: &[
        ("it_s_critical", 1.2, 15.0),
        ("big_shot", 1.1, 9.0),
        ("own", 0.8, 67.0),
        ("yun_tal_wildarrows", 0.6, 31.0),
        ("together", 0.2, 19.0),
        ("counted", -1.3, 0.0),
    ],
    ..PLAIN
};
const DOMINIK: Worth = Worth {
    id: "lord_dominik_s_regards",
    games: 96,
    seen: 0.3,
    reach: 5.0,
    with: &[
        ("enemies", 1.3, 22.0),
        ("big_shot", 0.8, 8.0),
        ("it_s_critical", 0.6, 10.0),
        ("own", 0.5, 38.0),
        ("yun_tal_wildarrows", 0.4, 18.0),
        ("counted", -1.1, 0.0),
    ],
    ..PLAIN
};
const BLOODTHIRSTER: Worth = Worth {
    id: "bloodthirster",
    games: 240,
    seen: 0.6,
    reach: 4.0,
    with: &[("own", 1.1, 44.0), ("it_s_critical", 0.9, 12.0), ("counted", -0.4, 0.0)],
    ..PLAIN
};
const ROD_OF_AGES: Worth = Worth {
    id: "rod_of_ages",
    games: 1663,
    seen: 1.8,
    reach: 3.7,
    over: Some(0.63),
    with: &[("overflow", 2.9, 19.0), ("own", 2.0, 69.0), ("counted", -0.8, 0.0)],
    ..PLAIN
};
const ARCHANGEL: Worth = Worth {
    id: "archangel_s_staff",
    games: 1204,
    seen: 1.1,
    reach: 3.7,
    over: Some(0.55),
    with: &[
        ("overflow", 2.2, 31.0),
        ("own", 1.3, 49.0),
        ("rod_of_ages", 0.9, 22.0),
        ("together", 0.4, 14.0),
        ("counted", -0.8, 0.0),
    ],
    ..PLAIN
};
const ACTUALIZER: Worth = Worth {
    id: "actualizer",
    games: 402,
    seen: 0.7,
    reach: 4.4,
    over: Some(0.66),
    with: &[("overflow", 2.6, 44.0), ("own", 1.2, 61.0), ("rod_of_ages", 0.7, 18.0), ("counted", -0.6, 0.0)],
    ..PLAIN
};
const RABADON: Worth = Worth {
    id: "rabadon_s_deathcap",
    games: 688,
    seen: 1.0,
    reach: 3.6,
    over: Some(0.62),
    with: &[("own", 1.6, 52.0), ("archangel_s_staff", 0.8, 17.0), ("rod_of_ages", 0.4, 9.0), ("counted", -0.6, 0.0)],
    ..PLAIN
};
const VOID_STAFF: Worth = Worth {
    id: "void_staff",
    games: 377,
    seen: 0.5,
    reach: 3.8,
    with: &[("enemies", 1.2, 26.0), ("own", 0.6, 24.0), ("counted", -0.2, 0.0)],
    ..PLAIN
};
const WINTER: Worth = Worth {
    id: "winter_s_approach",
    games: 212,
    seen: 0.4,
    reach: 4.2,
    with: &[("overflow", 0.9, 6.0), ("own", 0.5, 11.0), ("counted", -0.2, 0.0)],
    ..PLAIN
};
const BERSERKER: Worth = Worth { id: "berserker_s_greaves", games: 1344, seen: 1.9, reach: 1.2, ..PLAIN };
const STEELCAPS: Worth = Worth { id: "plated_steelcaps", games: 611, seen: 1.1, reach: 1.8, ..PLAIN };
const SORCERER: Worth = Worth { id: "sorcerer_s_shoes", games: 1580, seen: 1.7, reach: 1.1, ..PLAIN };
const MERCURY: Worth = Worth { id: "mercury_s_treads", games: 702, seen: 1.2, reach: 1.6, ..PLAIN };

/// Jinx with her first item.
pub const DEAD: Moment = Moment {
    bag: &["yun_tal_wildarrows"],
    chosen: &["big_shot", "it_s_critical"],
    gold: 2880,
    shop: &[INFINITY_EDGE, COLLECTOR, RUNAAN, DOMINIK],
    plan: &["infinity_edge", "the_collector"],
    boots: &[BERSERKER, STEELCAPS],
    matchup_boot: Some(("plated_steelcaps", MatchupReason::Marksmen, 2)),
    ..NOTHING
};
const FULL: Moment = Moment {
    bag: &[
        "yun_tal_wildarrows",
        "infinity_edge",
        "the_collector",
        "lord_dominik_s_regards",
        "bloodthirster",
        "berserker_s_greaves",
    ],
    shop: &[],
    plan: &[],
    past_core: true,
    ..DEAD
};
/// Ryze with a Tear under way.
pub const STACKING: Moment = Moment {
    champion: "ryze",
    bag: &["rod_of_ages", "tear_of_the_goddess", "sorcerer_s_shoes"],
    chosen: &["overflow"],
    gold: 1600,
    shop: &[ARCHANGEL, ACTUALIZER, RABADON, VOID_STAFF],
    plan: &["archangel_s_staff", "actualizer"],
    armor: (52.0, 41.0),
    ..NOTHING
};
pub const FIGHTING: Around = Around { minimized: true, ..NOTHING.around };

pub const COLLECTOR_CARD: Worth = Worth {
    id: "upgrade_collector",
    games: 35_757,
    seen: 3.6,
    reach: 0.9,
    over: Some(0.99),
    with: &[("yun_tal_wildarrows", 1.6, 22.0), ("own", 1.2, 9.0), ("counted", -0.3, 0.0)],
    place: Some(5),
    shop: &[("the_collector", 7.7, false), ("infinity_edge", 6.8, false)],
    trio: Some(Trio {
        partners: ["big_shot", "soul_siphon"],
        missing: &["soul_siphon"],
        games: 640,
        rate: 0.58,
        excess: 1.8,
    }),
    ..PLAIN
};
pub const MIND_CARD: Worth = Worth {
    id: "mind_to_matter",
    games: 9840,
    seen: 0.6,
    reach: 1.5,
    over: Some(0.91),
    with: &[("own", 0.3, 6.0), ("counted", -0.5, 0.0)],
    place: Some(52),
    shop: &[("infinity_edge", 6.3, false), ("bloodthirster", 4.9, false)],
    ..PLAIN
};
pub const GOLIATH_CARD: Worth = Worth {
    id: "goliath",
    games: 18_302,
    seen: -2.2,
    reach: 0.9,
    with: &[("own", 0.4, 4.0), ("counted", -0.7, 0.0)],
    trap: true,
    place: Some(87),
    shop: &[("infinity_edge", 5.7, false)],
    ..PLAIN
};
const SIPHON_CARD: Worth = Worth {
    id: "soul_siphon",
    games: 21_115,
    seen: 2.6,
    reach: 0.9,
    over: Some(0.98),
    with: &[("yun_tal_wildarrows", 1.4, 30.0), ("own", 1.1, 14.0), ("counted", -0.3, 0.0)],
    place: Some(9),
    shop: &[("infinity_edge", 7.9, false), ("bloodthirster", 5.4, false)],
    ..PLAIN
};
const VULNERABILITY_CARD: Worth = Worth {
    id: "vulnerability",
    games: 12_904,
    seen: 0.7,
    reach: 1.1,
    over: Some(0.8),
    with: &[("own", 0.8, 18.0), ("counted", -0.3, 0.0)],
    place: Some(44),
    shop: &[("infinity_edge", 7.2, false)],
    ..PLAIN
};
const SHRINK_CARD: Worth = Worth {
    id: "shrink_ray",
    games: 8377,
    seen: 2.0,
    reach: 1.4,
    over: Some(0.93),
    with: &[("yun_tal_wildarrows", 0.5, 7.0), ("own", 0.3, 2.0), ("counted", -0.2, 0.0)],
    place: Some(27),
    shop: &[("infinity_edge", 6.4, false), ("runaan_s_hurricane", 6.1, false)],
    ..PLAIN
};
const PUNCH_CARD: Worth = Worth {
    id: "mystic_punch",
    games: 6120,
    seen: 0.1,
    reach: 1.7,
    with: &[("own", 0.4, 12.0), ("counted", -0.2, 0.0)],
    place: Some(55),
    shop: &[("infinity_edge", 6.7, false)],
    ..PLAIN
};
pub const COLOSSUS_CARD: Worth = Worth {
    id: "courage_of_the_colossus",
    games: 7402,
    seen: 0.1,
    reach: 1.3,
    over: Some(0.7),
    with: &[("own", 0.2, 2.0), ("counted", -0.2, 0.0)],
    place: Some(61),
    shop: &[("infinity_edge", 6.3, false)],
    ..PLAIN
};
pub const CARDS: Moment =
    Moment { cards: &[Some(GOLIATH_CARD), Some(COLLECTOR_CARD), Some(MIND_CARD)], gold: 900, ..DEAD };

pub const ALL: [(&str, Moment); 27] = [
    (
        "start_builds",
        Moment {
            bag: &[],
            gold: 1400,
            shop: &[INFINITY_EDGE, COLLECTOR, Worth { lifted: Some(("it_s_critical", false)), ..RUNAAN }],
            plan: &["yun_tal_wildarrows", "infinity_edge", "the_collector"],
            builds: &[
                Build {
                    items: ["yun_tal_wildarrows", "infinity_edge", "runaan_s_hurricane"],
                    games: 1018,
                    points: 9.1,
                    fits: false,
                    source: BuildSource::Popular,
                },
                Build {
                    items: ["runaan_s_hurricane", "infinity_edge", "yun_tal_wildarrows"],
                    games: 316,
                    points: 8.9,
                    fits: true,
                    source: BuildSource::Popular,
                },
                Build {
                    items: ["hexoptics_c44", "infinity_edge", "runaan_s_hurricane"],
                    games: 374,
                    points: 8.4,
                    fits: false,
                    source: BuildSource::Popular,
                },
                Build {
                    items: ["the_collector", "infinity_edge", "lord_dominik_s_regards"],
                    games: 0,
                    points: 8.7,
                    fits: false,
                    source: BuildSource::Riemann,
                },
            ],
            ..DEAD
        },
    ),
    (
        "start_tear",
        Moment {
            bag: &[],
            gold: 1400,
            shop: &[ROD_OF_AGES, ARCHANGEL, ACTUALIZER],
            plan: &["rod_of_ages", "archangel_s_staff", "actualizer"],
            boots: &[SORCERER, MERCURY],
            matchup_boot: Some(("mercury_s_treads", MatchupReason::CrowdControl, 3)),
            builds: &[
                Build {
                    items: ["rod_of_ages", "archangel_s_staff", "actualizer"],
                    games: 1663,
                    points: 8.2,
                    fits: true,
                    source: BuildSource::Popular,
                },
                Build {
                    items: ["archangel_s_staff", "rod_of_ages", "actualizer"],
                    games: 1204,
                    points: 7.9,
                    fits: false,
                    source: BuildSource::Popular,
                },
                Build {
                    items: ["actualizer", "rod_of_ages", "rabadon_s_deathcap"],
                    games: 0,
                    points: 7.4,
                    fits: false,
                    source: BuildSource::Riemann,
                },
            ],
            ..STACKING
        },
    ),
    ("fight_saving", Moment { around: FIGHTING, ..DEAD }),
    ("fight_ready", Moment { gold: 3610, around: FIGHTING, ..DEAD }),
    ("fight_tear", Moment { around: FIGHTING, ..STACKING }),
    (
        "fight_changed",
        Moment {
            lead: Lead { wanted: None, replaced: Some("runaan_s_hurricane") },
            around: Around { news: true, ..FIGHTING },
            ..DEAD
        },
    ),
    ("fight_complete", Moment { around: FIGHTING, ..FULL }),
    ("fight_silent", Moment { around: Around { silence: Some(Silence { since: Some(3) }), ..FIGHTING }, ..DEAD }),
    ("dead", DEAD),
    ("dead_ready", Moment { gold: 3610, ..DEAD }),
    ("dead_changed", Moment { lead: Lead { wanted: None, replaced: Some("runaan_s_hurricane") }, ..DEAD }),
    ("dead_chosen", Moment { lead: Lead { wanted: Some("the_collector"), replaced: None }, ..DEAD }),
    ("dead_yours", Moment { selected: &["yun_tal_wildarrows", "infinity_edge", "runaan_s_hurricane"], ..DEAD }),
    (
        "dead_tear",
        Moment {
            bag: &[],
            gold: 800,
            shop: &[ROD_OF_AGES, ARCHANGEL, ACTUALIZER, RABADON],
            plan: &["rod_of_ages", "archangel_s_staff", "actualizer"],
            boots: &[SORCERER, MERCURY],
            matchup_boot: Some(("mercury_s_treads", MatchupReason::CrowdControl, 3)),
            ..STACKING
        },
    ),
    ("dead_stacking", STACKING),
    (
        "dead_second_waits",
        Moment {
            bag: &["rod_of_ages", "archangel_s_staff", "sorcerer_s_shoes"],
            gold: 1300,
            shop: &[ACTUALIZER, RABADON, VOID_STAFF, WINTER],
            plan: &["actualizer", "winter_s_approach"],
            selected: &["rod_of_ages", "actualizer", "winter_s_approach"],
            ..STACKING
        },
    ),
    (
        "dead_second_free",
        Moment {
            bag: &["rod_of_ages", "seraph_s_embrace", "sorcerer_s_shoes"],
            gold: 1700,
            shop: &[ACTUALIZER, RABADON, VOID_STAFF, WINTER],
            plan: &["actualizer", "winter_s_approach"],
            selected: &["rod_of_ages", "actualizer", "winter_s_approach"],
            ..STACKING
        },
    ),
    (
        "dead_refused",
        Moment {
            bag: &["yun_tal_wildarrows", "lord_dominik_s_regards", "berserker_s_greaves"],
            gold: 1550,
            selected: &["yun_tal_wildarrows", "mortal_reminder", "infinity_edge"],
            refused: &["mortal_reminder"],
            ..DEAD
        },
    ),
    (
        "dead_past_core",
        Moment {
            bag: &["yun_tal_wildarrows", "infinity_edge", "the_collector", "berserker_s_greaves"],
            gold: 1100,
            shop: &[RUNAAN, DOMINIK, BLOODTHIRSTER],
            plan: &["runaan_s_hurricane", "lord_dominik_s_regards"],
            past_core: true,
            ..DEAD
        },
    ),
    (
        "dead_sale",
        Moment {
            gold: 170,
            sale: Some(Selling {
                sell: "yun_tal_wildarrows",
                buy: Worth {
                    with: &[
                        ("it_s_critical", 1.2, 15.0),
                        ("big_shot", 1.1, 9.0),
                        ("own", 0.8, 67.0),
                        ("infinity_edge", 0.6, 31.0),
                        ("together", 0.2, 19.0),
                        ("counted", -1.3, 0.0),
                    ],
                    ..RUNAAN
                },
                trigger: SwapTrigger::FullBuildUpgrade,
                net: 1.4,
            }),
            ..FULL
        },
    ),
    ("dead_complete", FULL),
    ("dead_silent", Moment { around: Around { silence: Some(Silence { since: Some(3) }), ..NOTHING.around }, ..DEAD }),
    ("cards", CARDS),
    (
        "cards_four",
        Moment { cards: &[Some(SIPHON_CARD), Some(VULNERABILITY_CARD), Some(SHRINK_CARD), Some(PUNCH_CARD)], ..CARDS },
    ),
    (
        "cards_tie",
        Moment {
            cards: &[
                Some(Worth { over: Some(0.54), reach: 1.3, games: 2115, ..SIPHON_CARD }),
                Some(Worth {
                    seen: 2.4,
                    reach: 1.6,
                    games: 1904,
                    with: &[("yun_tal_wildarrows", 1.3, 26.0), ("own", 1.1, 12.0), ("counted", -0.3, 0.0)],
                    place: Some(11),
                    ..VULNERABILITY_CARD
                }),
                Some(PUNCH_CARD),
            ],
            ..CARDS
        },
    ),
    (
        "cards_unread",
        Moment {
            cards: &[Some(SHRINK_CARD), None, Some(COLOSSUS_CARD)],
            around: Around { given_up: true, ..NOTHING.around },
            ..CARDS
        },
    ),
    (
        "cards_poor",
        Moment {
            cards: &[
                Some(COLOSSUS_CARD),
                Some(Worth { seen: -0.2, place: Some(72), over: Some(0.95), ..MIND_CARD }),
                Some(GOLIATH_CARD),
            ],
            ..CARDS
        },
    ),
];
