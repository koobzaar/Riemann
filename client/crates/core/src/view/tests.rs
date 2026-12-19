//! What the badges and the Build panel say in each phase, from hand-made analyses.

use super::{badge::badges, panel::body, *};
use crate::{
    analysis::{
        Analysis, Badge, BuildOption, DefenseChip, DefenseSummary, ItemRow, Items, Ledger, OfferStatus, Offered,
        SellSwap, TEAR_ID,
    },
    api::{BuildSource, SwapTrigger},
    i18n::Locale,
    rules::DisplayState,
    why::{Tone, WhyLine},
};

fn pt() -> Locale {
    Locale::get("pt_br")
}

fn card(n: usize) -> DesignRect {
    let left = 300.0 * n as f64;
    DesignRect { left, top: 200.0, right: left + 250.0, bottom: 600.0 }
}

fn badge(rank: usize, wr_delta: f64) -> Badge {
    Badge {
        evidence: Default::default(),
        position: rank - 1,
        rank,
        name: format!("Augment {rank}"),
        icon: None,
        power_ranked: false,
        reason: "Top 20%".into(),
        close_call: rank == 1,
        top_percent: Some(20),
        why: Vec::new(),
        stats: "+1,0 pp · 900 jogos".into(),
        wr_delta: Some(wr_delta),
        trap: false,
    }
}

fn offered(badges: Vec<Badge>, partial: bool) -> Offered {
    Offered {
        titles: Vec::new(),
        badges,
        partial,
        status: OfferStatus::Ready,
        backend: None,
        failed: Vec::new(),
        read: Vec::new(),
    }
}

#[test]
fn an_unreadable_card_leaves_every_badge_neutral() {
    let cards = [card(0), card(1), card(2)];
    let shown = badges(&offered(vec![badge(1, 0.02), badge(2, -0.03)], true), &cards, pt());
    for b in &shown {
        assert_eq!((b.rank.as_ref(), b.first, b.close_call.as_ref()), (None, false, None), "it could be the best");
    }
    let full = badges(&offered(vec![badge(1, 0.02)], false), &cards, pt());
    assert!(full[0].first && full[0].close_call.is_some());
}

#[test]
fn a_trap_and_a_clear_loss_are_flagged_and_long_synergies_collapse() {
    let mut trap = badge(1, 0.01);
    trap.trap = true;
    trap.icon = Some("icon.png".into());
    trap.why = (0..6).map(|n| WhyLine::new(format!("synergy {n}"), "+0.10", Tone::Up)).collect();
    let cards = [card(0), card(1), card(2)];
    let shown = badges(&offered(vec![trap, badge(2, -0.01), badge(3, -0.03)], false), &cards, pt());
    let ranks: Vec<Option<(String, Tone)>> = shown.iter().map(|b| b.rank.clone()).collect();
    let says = |text: String, tone: Tone| Some((text, tone));
    assert_eq!(
        ranks,
        [
            says(pt().t("ui.trap_aug").into(), Tone::Down),
            says(pt().tf("ui.option", &[("rank", "2")]), Tone::Plain),
            says(pt().t("ui.avoid_aug").into(), Tone::Down),
        ]
    );
    assert!(shown[0].trap);
    assert_eq!(shown[0].icon.as_deref(), Some("icon.png"));
    assert!(shown[1].icon.is_none());
    let why: Vec<&str> = shown[0].why.iter().map(|l| l.text.as_str()).collect();
    assert_eq!(why, ["synergy 0", "synergy 1", "synergy 2", "+3"]);
}

#[test]
fn winrate_badges_keep_best_pick_headline_while_exposing_sidebar_power() {
    let mut best = badge(1, 0.03);
    best.evidence.power = Some((0.25, "+25%".into()));
    let shown = badges(&offered(vec![best, badge(2, 0.0), badge(3, -0.02)], false), &[card(0), card(1), card(2)], pt());
    assert_eq!(shown[0].rank.as_ref().map(|(t, _)| t.as_str()), Some(pt().t("ui.best_aug")));
    assert!(!shown[0].power_ranked);
    assert_eq!(shown[0].evidence.power.as_ref().map(|(_, s)| s.as_str()), Some("+25%"));
}

fn row(id: &str, owned: bool) -> ItemRow {
    ItemRow {
        id: id.into(),
        name: id.replace('_', " "),
        icon: None,
        owned,
        tear: false,
        close_call: false,
        variant_only: false,
        augment: None,
        required: false,
        reason: String::new(),
        stats: None,
        ledger: None,
        tie_with: None,
    }
}

fn items(path: Vec<ItemRow>, shop: Vec<ItemRow>) -> Items {
    Items {
        display: DisplayState::Shop,
        shop,
        path,
        boots: Vec::new(),
        matchup_boot: None,
        defense: None,
        builds: Vec::new(),
        tear: None,
        complete: false,
        post_core: false,
        target_items: 3,
        selected_build: None,
        swaps: Vec::new(),
    }
}

fn track(items: &Items) -> Track {
    match body(items, pt()) {
        Body::Track(track) => *track,
        other => panic!("a track, not {other:?}"),
    }
}

#[test]
fn the_tear_is_bought_first_as_a_coin_before_the_item_built_from_it() {
    let mut seraph = row("seraph_s_embrace", false);
    seraph.tear = true;
    let mut panel = items(vec![row("rod_of_ages", true), seraph.clone(), row("rabadon", false)], vec![seraph]);
    panel.tear = Some(row(TEAR_ID, false));

    let before = track(&panel);
    assert!(before.steps[0].coin && before.steps[0].step == Some(Step::Next), "{:?}", before.steps[0]);
    assert_eq!(before.hero, None, "the Tear is the next buy, not the Legendary");
    assert!(before.tear_next.is_some_and(|(label, _)| label.ends_with("seraph s embrace")));
    assert_eq!(before.count, "1/3");

    if let Some(tear) = &mut panel.tear {
        tear.owned = true;
    }
    let after = track(&panel);
    assert_eq!(after.steps[0].step, Some(Step::Owned));
    assert_eq!(after.hero.map(|h| h.tile.id), Some("seraph_s_embrace".into()));
    assert_eq!(after.count, "1/3", "the Tear is not a Legendary");
}

#[test]
fn a_close_call_names_the_runner_up_beside_the_pick() {
    let mut pick = row("death_s_dance", false);
    pick.close_call = true;
    pick.tie_with = Some(Box::new(row("sundered_sky", false)));
    let hero = track(&items(Vec::new(), vec![pick])).hero.expect("a pick");
    assert_eq!(hero.tie.map(|(runner_up, _)| runner_up.tile.id), Some("sundered_sky".into()));
}

#[test]
fn an_item_a_chosen_augment_asks_for_comes_before_the_build_picker() {
    let build = BuildOption {
        items: vec![row("zhonya_s_hourglass", false)],
        starters: Vec::new(),
        fits: false,
        score: None,
        source: BuildSource::Popular,
    };
    let mut asked = row("blade_of_the_ruined_king", false);
    asked.required = true;
    asked.augment = Some("Arma do Destino".into());
    let mut panel = items(Vec::new(), vec![asked]);
    panel.builds = vec![build];
    let Body::Picker { required, builds, .. } = body(&panel, pt()) else { panic!("the picker") };
    let required = required.expect("bought before picking a build");
    assert_eq!(required.tile.id, "blade_of_the_ruined_king");
    assert!(required.label.ends_with("Arma do Destino"), "{}", required.label);
    assert_eq!(builds.len(), 1);

    panel.shop[0].required = false;
    assert!(matches!(body(&panel, pt()), Body::Picker { required: None, .. }));
}

#[test]
fn swaps_show_two_at_most_and_an_anti_synergy_one_in_red() {
    let swap = |trigger: SwapTrigger, affordable: bool| SellSwap {
        sell: row("hextech_gunblade", true),
        buy: row("riftmaker", false),
        trigger,
        reason: "reason".into(),
        gain: "+0,10".into(),
        net_gold: 800,
        affordable,
    };
    let mut panel = items(Vec::new(), vec![row("riftmaker", false)]);
    panel.swaps = vec![
        swap(SwapTrigger::FullBuildUpgrade, true),
        swap(SwapTrigger::AntiSynergy, false),
        swap(SwapTrigger::ContextShift, false),
    ];
    let ((_, heading), rows) = track(&panel).swaps.expect("swaps");
    assert_eq!(heading, Tone::Down, "one swap undoes an anti-synergy");
    let shown: Vec<(bool, Tone)> = rows.iter().map(|r| (r.ready, r.detail.1)).collect();
    assert_eq!(shown, [(true, Tone::Up), (false, Tone::Down)]);
}

#[test]
fn badges_sit_beside_the_shop_and_a_minimized_panel_keeps_only_its_bar() {
    let analysis = Analysis {
        revision: 1,
        arena: None,
        catalog: std::sync::Arc::new(crate::testing::fixture("live_mapping_aram_mayhem")),
        locale: pt(),
        offered: Some(offered(vec![badge(1, 0.0), badge(2, 0.0)], false)),
        items: Some(items(Vec::new(), vec![row("riftmaker", false)])),
    };
    let cards = [Rect::new(0, 0, 100, 200), Rect::new(120, 0, 220, 200)];
    let client = Size::new(1920, 1080);
    let ranked = compose(&analysis, &cards, client, false);
    assert_eq!(ranked.badges.len(), 2);
    assert!(matches!(ranked.panel.and_then(|p| p.body), Some(Body::Track(_))), "the shop");
    let minimized = compose(&analysis, &cards, client, true).panel.expect("the bar");
    assert!(minimized.body.is_none() && minimized.switch_build.is_none());
}

#[test]
fn a_finished_build_says_so_instead_of_an_empty_panel() {
    let owned = ["a", "b", "c", "d", "e"].map(|id| row(id, true)).to_vec();
    let mut panel = items(owned, Vec::new());
    (panel.complete, panel.post_core, panel.target_items) = (true, true, 5);
    let done = track(&panel);
    assert_eq!(done.heading, (pt().t("ui.complete").to_owned(), Tone::Gold));
    assert_eq!((done.hero, done.count.as_str(), done.open_slots), (None, "5/5", 0));
}

fn chip(id: &str, best: bool) -> DefenseChip {
    DefenseChip { item: row(id, false), ratio: "1,0×".into(), best }
}

#[test]
fn a_finished_core_keeps_its_footer_only_for_boots_or_defense() {
    let mut panel = items(Vec::new(), vec![row("riftmaker", false), row("cosmic_drive", false)]);
    panel.post_core = true;
    let Body::CoreComplete { footer, choices, .. } = body(&panel, pt()) else { panic!("the core is complete") };
    assert_eq!((footer, choices.len()), (None, 2));

    panel.defense = Some(DefenseSummary {
        summary: String::new(),
        context: String::new(),
        line: "verdict".into(),
        chips: vec![chip("cloth_armor", true), chip("null_magic_mantle", false), chip("ruby_crystal", true)],
        ledger: Ledger { score: String::new(), sections: Vec::new() },
    });
    let Body::CoreComplete { footer: Some(footer), .. } = body(&panel, pt()) else { panic!("with the defense") };
    let row = footer.defense.expect("the defense row");
    let rings: Vec<Option<Tone>> = row.chips.iter().map(|c| c.tile.ring).collect();
    assert_eq!(rings, [Some(Tone::Gold), None, Some(Tone::Gold)], "every best value in gold");
    assert!(footer.choices.is_empty(), "the shop is the choice");
}

#[test]
fn boots_name_the_matchup_apart_and_sit_where_the_panel_has_room() {
    let mut panel = items(Vec::new(), vec![row("riftmaker", false), row("cosmic_drive", false)]);
    panel.boots = vec![row("sorcerer_s_shoes", false)];
    let footer = |panel: &Items| super::footer::footer(panel, pt());
    assert!(matches!(footer(&panel).boots, Boots::Compact { .. }));
    assert_eq!(footer(&panel).choices.len(), 1, "beside the alternatives");

    panel.matchup_boot = Some(ItemRow { reason: "2 atiradores inimigos".into(), ..row("plated_steelcaps", false) });
    let Boots::Split { lines } = footer(&panel).boots else { panic!("split") };
    let shown: Vec<(&str, &str)> = lines.iter().map(|l| (l.tile.id.as_str(), l.reason.as_str())).collect();
    assert_eq!(shown, [("sorcerer_s_shoes", ""), ("plated_steelcaps", "2 atiradores inimigos")]);

    panel.matchup_boot = None;
    panel.builds = vec![BuildOption {
        items: vec![row("riftmaker", false)],
        starters: Vec::new(),
        fits: false,
        score: None,
        source: BuildSource::Popular,
    }];
    assert!(matches!(footer(&panel).boots, Boots::Named { .. }), "the picker leaves the row free");
    assert!(footer(&panel).choices.is_empty());
}
