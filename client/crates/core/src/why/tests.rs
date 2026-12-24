use serde_json::json;

use super::*;
use crate::{
    api::{AugmentRecommendation, AugmentsResponse, ItemRecommendation, ItemsResponse, Reason, Score},
    testing::fixture,
};

fn reason(code: &str, message: &str, delta: f64) -> Reason {
    Reason { code: code.into(), message: message.into(), delta_logit: delta, related_id: None, related_kind: None }
}

fn nameless() -> LiveMapping {
    serde_json::from_value(json!({"snapshot_id": "s", "champions": {}, "items": {}, "non_build_items": []}))
        .expect("mapping")
}

/// Every answer recorded from the backend, as it came and with what an older or odd one lacks.
fn scores() -> Vec<(String, Score)> {
    let mut scores = Vec::new();
    for name in ["items_opening", "items_post_core", "items_boots"] {
        for rec in fixture::<ItemsResponse>(name).recommendations {
            scores.push((format!("{name} {}", rec.item_id), rec.score));
        }
    }
    for rec in fixture::<AugmentsResponse>("augments").recommendations {
        scores.push((format!("augment {}", rec.canonical_id), rec.score));
    }
    let varied = |change: fn(&mut Score)| {
        scores.iter().cloned().map(move |(name, mut score)| {
            change(&mut score);
            (name, score)
        })
    };
    let without_power = varied(|score| score.power_score = None);
    let near_zero = varied(|score| score.composite_score = 0.0004);
    let unexplained = varied(|score| score.reasons.truncate(1));
    without_power.chain(near_zero).chain(unexplained).collect::<Vec<_>>().into_iter().chain(scores.clone()).collect()
}

#[test]
fn the_rows_of_an_account_add_up_to_its_totals_as_shown() {
    for (name, score) in scores() {
        let account = Account::of(&score).expect("a number");
        let shown = |rows: &[Row]| rows.iter().fold(Points::default(), |sum, row| sum + row.points);
        let damage = |rows: &[Row]| rows.iter().map(|row| row.damage).sum::<i32>();
        assert_eq!(shown(&account.rows), account.total, "{name}");
        assert_eq!(shown(&account.brief()), account.total, "{name}: in short");
        assert_eq!(damage(&account.rows), account.damage.unwrap_or_default(), "{name}: damage");
        assert_eq!(damage(&account.brief()), account.damage.unwrap_or_default(), "{name}: damage in short");
        assert_eq!(Some(account.total), Points::of(score.gain()), "{name}: the number beside the item");
        for (start, width) in bars(&account.rows, account.total) {
            assert!(start >= 0.0 && start + width <= 1.001, "{name}: a bar out of its scale: {start} {width}");
        }
    }
}

#[test]
fn an_account_names_each_cause_once_with_both_of_its_numbers() {
    let mut score = fixture::<ItemsResponse>("items_post_core").recommendations.remove(0).score;
    let with = |delta: f64| Reason {
        related_id: Some("rod_of_ages".into()),
        related_kind: Some(crate::api::EntityKind::Item),
        ..reason("mechanics_with", "", delta)
    };
    score.association_mean_logit = 0.04;
    score.reasons = vec![
        reason("own_mechanics", "", 0.08),
        with(0.1),
        with(0.06),
        reason("reference_context", "", -0.04),
        reason("enemy_mechanics", "", 0.02),
        reason("damage_matchup", "", 0.02),
        reason("tiny_a", "", 0.0009),
        reason("tiny_b", "", 0.0009),
    ];
    score.composite_score = 0.2818;
    score.power_score = Some(1.25);
    score.power_reasons = serde_json::from_value(json!([
        {"code": "own_power", "delta_power": 0.9},
        {"code": "power_with", "delta_power": 0.3, "related_id": "rod_of_ages", "related_kind": "item"},
        {"code": "enemy_power", "delta_power": 0.05},
    ]))
    .expect("power reasons");
    let account = Account::of(&score).expect("a number");
    let rod = Cause::With { id: "rod_of_ages".into(), kind: crate::api::EntityKind::Item };
    let rows: Vec<(&Cause, i32, i32)> =
        account.rows.iter().map(|row| (&row.cause, row.points.tenths(), row.damage)).collect();
    assert_eq!(account.total.tenths(), 70);
    assert_eq!(
        rows,
        [
            (&Cause::Games, 10, 0),
            (&rod, 40, 30),
            (&Cause::Own, 20, 90),
            (&Cause::Enemies, 10, 5),
            (&Cause::Counted, -10, 0),
        ]
    );
}

#[test]
fn a_sale_takes_the_sold_item_from_the_new_ones_account() {
    let score = fixture::<ItemsResponse>("items_post_core").recommendations.remove(0).score;
    let new = Account::of(&score).expect("a number");
    let net = Points::of(0.014).expect("a number");
    let sale = new.clone().after_selling("rod_of_ages", net);
    let sold = sale.rows.last().expect("the row of the sold item");
    assert_eq!((&sold.cause, new.total + sold.points), (&Cause::Sold("rod_of_ages".into()), net));
    assert_eq!(sale.brief().last(), Some(sold), "said in short too");
    let brief = sale.brief().iter().fold(Points::default(), |sum, row| sum + row.points);
    assert_eq!((brief, sale.damage), (net, None));
}

#[test]
fn phrases_pick_the_right_variant() {
    let mapping = nameless();
    let names = Names { mapping: &mapping, locale: Locale::get("pt_br") };
    let say = |code: &str, message: &str, delta: f64| phrase(&reason(code, message, delta), &names);
    let ally = |message: &str, delta: f64| say("ally_synergy_ability_power", message, delta).0;
    assert_eq!(ally("users 2.5 of 4", -0.1), "Poucos aliados usam poder de habilidade (2,5 de 4)");
    assert_eq!(ally("users 3.02 of 4", 0.1), "Aliados que usam poder de habilidade (3 de 4)");
    assert_eq!(ally("users 0.0 of 4", 0.1), "Nenhum aliado usa poder de habilidade");
    assert_eq!(ally("no numbers", 0.1), "Bom para aliados com poder de habilidade");
    let regen = say("dawncore_mana_regen", "0 regen items", 0.0).0;
    assert_eq!(regen, "Sem itens de regeneração de mana para crescer");
    // Python's int(round(2.5)) is 2 (half to even).
    assert_eq!(say("anti_tank_hp", "2.5 tanks", 0.1).0, "Dano em % da vida contra 2 inimigos com muita vida");
    assert_eq!(say("rabadon_ap_scaling", "", -0.2).0, "Você ainda tem pouco poder de habilidade para crescer");
    // A numbered phrase without its number falls back to the backend message, marked.
    assert_eq!(say("jaksho_bonus_resists", "Jak'Sho bonus", 0.1), ("Jak'Sho bonus".into(), false));
    assert_eq!(say("brand_new_code", "", 0.1), ("brand_new_code".into(), false));
}

#[test]
fn the_backends_mechanic_messages_read_as_phrases_in_every_language() {
    // Messages as the backend writes them.
    let sent = [
        reason("randuin_crit_reduction", "Reduces enemy crit damage (crit threat 1.5)", 0.12),
        reason("frozen_heart_as_slow", "Slows 3 attack-speed enemies", 0.08),
        reason("jaksho_bonus_resists", "Jak'Sho stacks +30 Armor / +30 MR in combat", 0.05),
        reason("spirit_visage_shield_heal", "Amplifies 2 shield/heal sources by 25%", 0.07),
        reason("dawncore_mana_regen", "Dawncore scales with 3 mana-regen items", 0.075),
        reason("dawncore_mana_regen", "Dawncore has 0 mana-regen items to scale from", -0.04),
        reason("high_hp_resist_efficiency", "Resistances outvalue Health at 3500 HP", 0.05),
        reason("high_hp_resist_efficiency", "Resistances outvalue pure Health at 3500 HP", -0.05),
        reason("ally_synergy_attack_speed", "Attack-speed allies: 0.0/4 (-0.400 logit)", -0.4),
        reason("ally_synergy_attack_speed", "Attack-speed allies: 0.4/4 (-0.240 logit)", -0.24),
        reason("ally_synergy_attack_speed", "Attack-speed allies: 3.0/4 (+0.100 logit)", 0.1),
        reason("enemy_mechanics", "Against this enemy team (+0.040 logit)", 0.04),
        reason("damage_matchup", "Against this enemy team (+0.040 logit)", 0.04),
    ];
    let mapping = nameless();
    for (code, _) in Locale::available() {
        let names = Names { mapping: &mapping, locale: Locale::get(code) };
        for r in &sent {
            let (text, known) = phrase(r, &names);
            assert!(known && !text.is_empty() && !text.contains('{'), "{code} {}: {text}", r.code);
        }
    }
    let names = Names { mapping: &mapping, locale: Locale::get("pt_br") };
    let said: Vec<String> = sent[8..11].iter().map(|r| phrase(r, &names).0).collect();
    assert_eq!(
        said,
        [
            "Nenhum aliado usa vel. de ataque",
            "Poucos aliados usam vel. de ataque (0,4 de 4)",
            "Aliados que usam vel. de ataque (3 de 4)",
        ]
    );
}

/// The first item recorded past the core, changed by `change`.
fn item(change: impl FnOnce(&mut ItemRecommendation)) -> ItemRecommendation {
    let mut rec = fixture::<ItemsResponse>("items_post_core").recommendations.remove(0);
    rec.physical_metrics = Default::default();
    rec.score.reasons.clear();
    change(&mut rec);
    rec
}

fn texts(notes: Vec<Note>) -> Vec<String> {
    notes.into_iter().map(|note| note.text).collect()
}

#[test]
fn crit_above_100_says_what_it_turns_into_and_is_a_waste_only_when_it_turns_into_nothing() {
    let mapping: LiveMapping = fixture("live_mapping_aram_mayhem");
    let names = Names { mapping: &mapping, locale: Locale::get("pt_br") };
    let notes = |converted: serde_json::Value| {
        texts(item_notes(
            &item(|rec| {
                rec.physical_metrics.wasted_crit_added = 0.125;
                rec.physical_metrics.converted_overflow_stats = serde_json::from_value(converted).expect("stats");
                rec.score.reasons = vec![reason("excess_crit_converted", "Excess crit is converted", 0.0)];
            }),
            &names,
        ))
    };
    let turned = notes(json!({"adaptive_force": 18.0, "lifesteal_fraction": 0.05, "from_a_newer_server": 3.0}));
    assert_eq!(
        turned[..2],
        ["O crítico acima de 100% vira 18 de força adaptativa", "O crítico acima de 100% vira 5% de roubo de vida",]
    );
    assert!(!turned.iter().any(|text| text.contains("se perde")), "{turned:?}");
    assert_eq!(notes(json!({}))[0], "12% do crítico passa de 100% e se perde");
}

#[test]
fn what_the_backend_says_to_itself_never_reaches_the_player() {
    let mapping: LiveMapping = fixture("live_mapping_aram_mayhem");
    let names = Names { mapping: &mapping, locale: Locale::get("en_us") };
    let rec = item(|rec| {
        rec.warnings = vec!["low_baseline_sample".into(), "internal_shrinkage_fallback".into()];
        rec.score.reasons = vec![reason("brand_new_code", "prior = 0.31", 0.0)];
    });
    let said = texts(item_notes(&rec, &names));
    assert!(said.iter().any(|text| text == "Few games to compare with"), "{said:?}");
    assert!(!said.iter().any(|text| text.contains("shrinkage") || text.contains("prior")), "{said:?}");
}

#[test]
fn a_popular_trap_is_named_against_the_card() {
    let mapping: LiveMapping = fixture("live_mapping_aram_mayhem");
    let mut rec: AugmentRecommendation = fixture::<AugmentsResponse>("augments").recommendations.remove(0);
    rec.score.is_popular_trap = true;
    let notes = augment_notes(&rec, &Names { mapping: &mapping, locale: Locale::get("pt_br") });
    let trap = notes.iter().find(|note| note.text.starts_with("Armadilha popular")).expect("the trap");
    assert_eq!(trap.tone, Tone::Down);
}
