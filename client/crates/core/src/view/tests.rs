//! What the badges and the Build panel say in each phase, from hand-made analyses.

use super::{panel::body, *};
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

const fn card(left: f64) -> Option<DesignRect> {
    Some(DesignRect { left, top: 200.0, right: left + 250.0, bottom: 600.0 })
}

const CARDS: [Option<DesignRect>; 3] = [card(0.0), card(300.0), card(600.0)];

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

fn analysis(offered: Offered, items: Option<Items>) -> Analysis {
    Analysis {
        revision: 1,
        arena: None,
        catalog: std::sync::Arc::new(crate::testing::fixture("live_mapping_aram_mayhem")),
        locale: pt(),
        offered: Some(offered),
        items,
    }
}

fn shown(offered: Offered) -> Vec<BadgeView> {
    compose(&analysis(offered, None), &CARDS, Around::default()).0
}

#[test]
fn an_unreadable_card_or_one_replaced_a_while_ago_leaves_every_badge_neutral() {
    let two = |partial| analysis(offered(vec![badge(1, 0.02), badge(2, -0.03)], partial), None);
    for (partial, outdated) in [(true, false), (false, true)] {
        for b in compose(&two(partial), &CARDS, Around { outdated, ..Around::default() }).0 {
            assert_eq!((b.rank, b.first, b.close_call), (None, false, None), "the other card could be the best");
        }
    }
    let (full, _) = compose(&two(false), &CARDS, Around::default());
    assert!(full[0].first && full[0].close_call.is_some());
}

#[test]
fn a_card_just_replaced_takes_its_badge_and_leaves_the_others_their_places() {
    let ranked = analysis(offered(vec![badge(1, 0.0), badge(2, 0.0), badge(3, 0.0)], false), None);
    let (left, _) = compose(&ranked, &[None, CARDS[1], CARDS[2]], Around::default());
    let places: Vec<_> = left.iter().map(|b| (b.name.as_str(), b.rank.is_some())).collect();
    assert_eq!(places, [("Augment 2", true), ("Augment 3", true)]);
}

#[test]
fn a_trap_and_a_clear_loss_are_flagged_and_long_synergies_collapse() {
    let mut trap = badge(1, 0.01);
    trap.trap = true;
    trap.icon = Some("icon.png".into());
    trap.why = (0..6).map(|n| WhyLine::new(format!("synergy {n}"), "+0.10", Tone::Up)).collect();
    let shown = shown(offered(vec![trap, badge(2, -0.01), badge(3, -0.03)], false));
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
    let shown = shown(offered(vec![best, badge(2, 0.0), badge(3, -0.02)], false));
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
    let shop = items(Vec::new(), vec![row("riftmaker", false)]);
    let analysis = analysis(offered(vec![badge(1, 0.0), badge(2, 0.0)], false), Some(shop));
    let (badges, panel) = compose(&analysis, &CARDS, Around::default());
    assert_eq!(badges.len(), 2);
    assert!(matches!(panel.and_then(|p| p.body), Some(Body::Track(_))), "the shop");
    let minimized = compose(&analysis, &CARDS, Around { minimized: true, ..Around::default() }).1.expect("the bar");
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

fn build(first: &str) -> BuildOption {
    BuildOption {
        items: vec![row(first, false), row("rabadon_s_deathcap", false), row("shadowflame", false)],
        starters: Vec::new(),
        fits: false,
        score: None,
        source: BuildSource::Popular,
    }
}

#[test]
fn a_folded_bar_names_the_next_item_while_builds_are_on_offer() {
    let folded = Around { minimized: true, ..Around::default() };
    let preview = |items: Items| {
        let analysis = analysis(offered(Vec::new(), false), Some(items));
        compose(&analysis, &CARDS, folded).1.expect("the bar").preview.map(|tile| tile.id)
    };
    let on_offer = |shop| Items { builds: vec![build("rod_of_ages")], ..items(Vec::new(), shop) };
    assert_eq!(preview(on_offer(vec![row("riftmaker", false)])).as_deref(), Some("riftmaker"));
    assert_eq!(preview(on_offer(Vec::new())).as_deref(), Some("rod_of_ages"), "nothing ranked: a build's first");
    assert_eq!(preview(Items { complete: true, ..items(Vec::new(), Vec::new()) }), None);
}

#[test]
fn with_a_finished_item_the_builds_on_offer_come_after_the_next_item() {
    let first = |owned: Vec<ItemRow>| {
        let items = Items { builds: vec![build("rod_of_ages")], ..items(owned, vec![row("riftmaker", false)]) };
        match body(&items, pt()) {
            Body::Picker { required, .. } => required.map(|slot| (slot.label, slot.tile.id)),
            other => panic!("the picker, not {other:?}"),
        }
    };
    assert_eq!(first(Vec::new()), None, "the build is picked first");
    let next = Some(("Próximo item".to_owned(), "riftmaker".to_owned()));
    assert_eq!(first(vec![row("luden_s_echo", true)]), next);
}
