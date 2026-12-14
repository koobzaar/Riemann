use serde_json::json;

use super::phrase::line;
use super::*;
use crate::api::{
    AugmentRecommendation, AugmentsResponse, Defense, DefenseMatchup, ItemsResponse, PlayerStats, Reason,
};

fn fixture<T: serde::de::DeserializeOwned>(name: &str) -> T {
    let path = format!("{}/tests/fixtures/api/{name}.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).expect("recorded fixture")).expect("matches the contract")
}

fn reason(code: &str, message: &str, delta: f64) -> Reason {
    Reason { code: code.into(), message: message.into(), delta_logit: delta, related_id: None, related_kind: None }
}

fn all_text(sections: &[WhySection]) -> Vec<String> {
    sections
        .iter()
        .flat_map(|s| {
            [s.title.clone(), s.total.clone()]
                .into_iter()
                .chain(s.lines.iter().flat_map(|l| [l.text.clone(), l.value.clone()]))
        })
        .collect()
}

#[test]
fn recorded_responses_render_without_raw_placeholders() {
    // Catches a phrase whose argument is never filled ("{count}" on screen) in any language.
    let mapping = fixture::<LiveMapping>("live_mapping_aram_mayhem");
    let items = [fixture::<ItemsResponse>("items_post_core"), fixture::<ItemsResponse>("items_opening")];
    let augments = fixture::<AugmentsResponse>("augments");
    for (code, _) in Locale::available() {
        let locale = Locale::get(code);
        let names = Names { mapping: &mapping, locale };
        for response in &items {
            for (rank, rec) in response.recommendations.iter().enumerate() {
                let other = response.recommendations.get(usize::from(rank == 0));
                for text in all_text(&item_ledger(rec, other, rank + 1, Some(4), locale, &names)) {
                    assert!(!text.contains('{'), "{code}: {text}");
                }
            }
            if let Some(defense) = &response.defense {
                for text in all_text(&defense_ledger(defense, None, locale)) {
                    assert!(!text.contains('{'), "{code}: {text}");
                }
            }
        }
        for rec in &augments.recommendations {
            for line in augment_reasons(rec, locale, &names) {
                assert!(!line.text.contains('{'), "{code}: {}", line.text);
            }
        }
    }
}

#[test]
fn phrases_pick_the_right_variant() {
    let mapping: LiveMapping =
        serde_json::from_value(json!({"snapshot_id": "s", "champions": {}, "items": {}, "non_build_items": []}))
            .expect("mapping");
    let pt = Locale::get("pt_br");
    let names = Names { mapping: &mapping, locale: pt };
    let say = |r: Reason| phrase(&r, pt, &names);
    assert_eq!(say(reason("ally_synergy_ability_power", "users 2.5 of 4", -0.1)).0, "Poucos aliados de PdH (2,5/4)");
    assert_eq!(say(reason("ally_synergy_ability_power", "users 3.02 of 4", 0.1)).0, "Aliados de PdH (3/4)");
    assert_eq!(say(reason("ally_synergy_ability_power", "users 0.0 of 4", 0.1)).0, "Sem aliados de PdH");
    assert_eq!(say(reason("ally_synergy_ability_power", "no numbers", 0.1)).0, "Sinergia de PdH com aliados");
    assert_eq!(say(reason("dawncore_mana_regen", "0 regen items", 0.0)).0, "Alvorada sem itens de regen. de mana");
    // Python's int(round(2.5)) is 2 (half to even).
    assert_eq!(say(reason("anti_tank_hp", "2.5 tanks", 0.1)).0, "Dano %Vida contra 2 tanques");
    assert_eq!(say(reason("rabadon_ap_scaling", "", -0.2)).0, "Rabadon sem PdH acumulado ainda");
    // A numbered phrase without its number falls back to the backend message, marked.
    assert_eq!(say(reason("jaksho_bonus_resists", "Jak'Sho bonus", 0.1)), ("Jak'Sho bonus".into(), false));
    assert_eq!(say(reason("brand_new_code", "", 0.1)), ("brand_new_code".into(), false));
    let unknown = line(&reason("brand_new_code", "Something new", 0.001), pt, &names, false);
    assert_eq!((unknown.value.as_str(), unknown.tone, unknown.code.as_str()), ("0,0 pp", Tone::Zero, "brand_new_code"));
}

#[test]
fn mechanics_lines_add_up_to_the_total() {
    // Terms that round to 0.0 pp alone are summed into "Smaller effects" so the lines still
    // add up to the Mechanics total.
    let mut rec = fixture::<ItemsResponse>("items_post_core").recommendations.remove(0);
    rec.score.power_score = None; // the win-rate scale's ledger
    rec.score.reasons = vec![
        reason("crit_overcap_penalty", "3.5", -0.2),
        reason("weapon_of_destiny_class_fit", "", 0.3),
        reason("tiny_a", "", 0.0015),
        reason("tiny_b", "", 0.0015),
        reason("zero", "", 0.0),
    ];
    let mapping = fixture::<LiveMapping>("live_mapping_aram_mayhem");
    let en = Locale::get("en_us");
    let ledger = item_ledger(&rec, None, 1, Some(4), en, &Names { mapping: &mapping, locale: en });
    let mechanics: Vec<(&str, &str)> = ledger[1].lines.iter().map(|l| (l.text.as_str(), l.value.as_str())).collect();
    assert_eq!(
        mechanics,
        [
            ("Weapon of Destiny grows the main stat on this item", "+7.5 pp"),
            ("Wastes 3.5% crit chance over 100%", "−5.0 pp"),
            ("Smaller effects", "+0.1 pp"),
        ]
    );
    assert!(ledger[4].lines.iter().any(|l| l.code == "zero"), "a zero term is context, not a score line");
}

#[test]
fn live_resistances_read_as_no_change_and_float_noise_as_whole_points() {
    let pt = Locale::get("pt_br");
    let resist = |defense: &DefenseMatchup, stats: &PlayerStats| -> Vec<(String, String)> {
        defense_ledger(defense, Some(stats), pt)[1].lines.iter().map(|l| (l.text.clone(), l.value.clone())).collect()
    };
    let pair = |text: &str, value: &str| (text.to_owned(), value.to_owned());
    // The recorded KIWI stats against enemies without penetration.
    let live = PlayerStats {
        armor: 134.6925048828125,
        magic_resist: 138.19325256347656,
        max_health: 3610.267,
        basic_attack: None,
    };
    let mut defense = DefenseMatchup {
        verdict: Some(Defense::Health),
        value_health: 1.0,
        value_armor: 0.5,
        value_mr: 0.5,
        physical_share: 0.5,
        effective_armor: live.armor,
        effective_mr: live.magic_resist,
        enemies: vec![],
    };
    assert_eq!(resist(&defense, &live), [pair("Armadura", "134,7 → 134,7"), pair("RM", "138,2 → 138,2")]);
    // 70 × (1 − 0.3) is 48.99999999999999 in floats.
    defense.effective_armor = 70.0 * (1.0 - 0.3);
    defense.effective_mr = 45.0;
    let stats = PlayerStats { armor: 70.0, magic_resist: 45.0, max_health: 2000.0, basic_attack: None };
    assert_eq!(resist(&defense, &stats), [pair("Armadura", "70 → 49"), pair("RM", "45 → 45")]);
}

#[test]
fn a_completed_weighted_trio_names_both_partners_with_its_weight() {
    let mapping = fixture::<LiveMapping>("live_mapping_aram_mayhem");
    let mut recorded: serde_json::Value = fixture("augments");
    let card = &mut recorded["recommendations"][0];
    card["is_popular_trap"] = json!(false);
    card["reasons"] = json!([{"code": "empirical_augment_trio", "message": "trio", "delta_logit": 0.25}]);
    card["trio_matches"] = json!([{
        "partner_augment_ids": ["goliath", "steel_your_heart"], "completed": true, "games": 161, "win_rate": 0.708
    }]);
    card["top_item_pivots"] = json!([]);
    card["power_score"] = json!(null); // the win-rate scale's card
    let rec: AugmentRecommendation = serde_json::from_value(card.clone()).expect("still the contract");
    let en = Locale::get("en_us");
    let lines = augment_reasons(&rec, en, &Names { mapping: &mapping, locale: en });
    let texts: Vec<(&str, &str)> = lines.iter().map(|l| (l.text.as_str(), l.value.as_str())).collect();
    assert_eq!(texts, [("Completes trio w/ Goliath + Steel Your Heart", "+6.2 pp")]);
}

#[test]
fn a_popular_trap_is_named_against_the_card() {
    let mapping = fixture::<LiveMapping>("live_mapping_aram_mayhem");
    let mut recorded: serde_json::Value = fixture("augments");
    let card = &mut recorded["recommendations"][0];
    card["is_popular_trap"] = json!(true);
    let rec: AugmentRecommendation = serde_json::from_value(card.clone()).expect("still the contract");
    let pt = Locale::get("pt_br");
    let lines = augment_reasons(&rec, pt, &Names { mapping: &mapping, locale: pt });
    let trap = lines.iter().find(|l| l.text == "Armadilha popular").expect("the trap line");
    assert_eq!(trap.tone, Tone::Down);
}

#[test]
fn the_backends_mechanic_messages_read_as_phrases_in_every_language() {
    // Messages as the backend's `defense.py` and `recommender.py` write them.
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
    ];
    let mapping: LiveMapping =
        serde_json::from_value(json!({"snapshot_id": "s", "champions": {}, "items": {}, "non_build_items": []}))
            .expect("mapping");
    for (code, _) in Locale::available() {
        let locale = Locale::get(code);
        let names = Names { mapping: &mapping, locale };
        for r in &sent {
            let (text, known) = phrase(r, locale, &names);
            assert!(known && !text.is_empty() && !text.contains('{'), "{code} {}: {text}", r.code);
        }
    }
    let pt = Locale::get("pt_br");
    let names = Names { mapping: &mapping, locale: pt };
    let said: Vec<String> = sent[8..].iter().map(|r| phrase(r, pt, &names).0).collect();
    assert_eq!(
        said,
        [
            "Sem aliados de vel. de ataque",
            "Poucos aliados de vel. de ataque (0,4/4)",
            "Aliados de vel. de ataque (3/4)"
        ]
    );
}

#[test]
fn an_augment_card_lists_its_synergies_largest_first_then_its_trio_and_what_it_opens() {
    let mapping = fixture::<LiveMapping>("live_mapping_aram_mayhem");
    let mut recorded: serde_json::Value = fixture("augments");
    let card = &mut recorded["recommendations"][0];
    card["reasons"] = json!([
        {"code": "small", "message": "small", "delta_logit": 0.05},
        {"code": "none", "message": "none", "delta_logit": 0.0},
        {"code": "loss", "message": "loss", "delta_logit": -0.30},
        {"code": "large", "message": "large", "delta_logit": 0.20},
    ]);
    card["is_popular_trap"] = json!(false);
    card["trio_matches"] =
        json!([{"partner_augment_ids": ["goliath"], "completed": false, "games": 812, "win_rate": 0.561}]);
    card["top_item_pivots"] =
        json!([{"item_id": "rabadon_s_deathcap", "display_name": "", "reason_codes": ["stat_pivot"]}]);
    card["power_score"] = json!(null); // the win-rate scale's card
    let pt = Locale::get("pt_br");
    let names = Names { mapping: &mapping, locale: pt };
    let rec: AugmentRecommendation = serde_json::from_value(card.clone()).expect("still the contract");
    let lines = augment_reasons(&rec, pt, &names);
    let shown: Vec<(&str, &str)> = lines.iter().map(|l| (l.text.as_str(), l.value.as_str())).collect();
    let goliath = mapping.augment_name("goliath", "pt_br");
    let trio = pt.tf("why.trio", &[("partners", &goliath)]);
    assert_eq!(shown, [("loss", "−7,5 pp"), ("large", "+5,0 pp"), ("small", "+1,2 pp"), (trio.as_str(), "56% · 812")]);

    card["top_item_pivots"][0]["reason_codes"] = json!(["mayhem_aug_rabadon"]);
    let rec: AugmentRecommendation = serde_json::from_value(card.clone()).expect("still the contract");
    let opens = augment_reasons(&rec, pt, &names).pop().expect("a last line");
    let rabadon = mapping.item_name("rabadon_s_deathcap", "pt_br");
    assert_eq!(opens.text, pt.tf("why.opens_build", &[("item", &rabadon)]), "an augment-driven pivot only");
}

#[test]
fn a_defense_verdict_from_a_newer_backend_keeps_the_build_panel_and_highlights_nothing() {
    let mut recorded: serde_json::Value = fixture("items_post_core");
    recorded["defense"]["verdict"] = json!("mixed");
    let response: ItemsResponse = serde_json::from_value(recorded).expect("an unknown verdict is not a broken answer");
    let mut defense = response.defense.expect("the defense row");
    assert_eq!(defense.verdict, None);
    let highlighted = |defense: &DefenseMatchup| {
        let ledger = defense_ledger(defense, None, Locale::get("pt_br"));
        ledger[2].lines.iter().filter(|l| l.tone == Tone::Up).count()
    };
    assert_eq!(highlighted(&defense), 0);
    defense.verdict = Some(Defense::Armor);
    assert_eq!(highlighted(&defense), 1);
}

#[test]
fn on_the_power_scale_an_item_ledger_leads_with_its_power_terms() {
    let mut rec = fixture::<ItemsResponse>("items_post_core").recommendations.remove(0);
    let mut other = rec.clone();
    rec.score.power_score = Some(2.164);
    rec.score.power_complete = Some(false);
    rec.score.power_reasons = serde_json::from_value(json!([
        {"code": "own_power", "delta_power": 1.8},
        {"code": "power_with", "delta_power": 0.364, "related_id": "rabadon_s_deathcap", "related_kind": "item"},
        {"code": "power_with", "delta_power": 0.0001, "related_id": "rod_of_ages", "related_kind": "item"},
    ]))
    .expect("power reasons");
    other.score.power_score = Some(2.0);
    let mapping = fixture::<LiveMapping>("live_mapping_aram_mayhem");
    let pt = Locale::get("pt_br");
    let ledger = item_ledger(&rec, Some(&other), 1, Some(4), pt, &Names { mapping: &mapping, locale: pt });
    assert_eq!((ledger[0].title.as_str(), ledger[0].total.as_str()), ("Poder", "+216%"));
    let rabadon = mapping.item_name("rabadon_s_deathcap", "pt_br");
    let lines: Vec<(&str, &str)> = ledger[0].lines.iter().map(|l| (l.text.as_str(), l.value.as_str())).collect();
    let with = format!("Com {rabadon}");
    // A term under 0,1% gets no line; an uncounted effect is named.
    assert_eq!(
        lines,
        [("No campeão sozinho", "+180%"), (with.as_str(), "+36%"), ("Alguns efeitos dele não entram na conta", "")]
    );
    assert_eq!(ledger[1].lines[0].value, "+16%");
}

#[test]
fn power_numbers_are_shown_only_when_power_orders_the_list() {
    let mut response = fixture::<ItemsResponse>("items_post_core");
    response.recommendations[0].score.power_score = Some(2.0);
    response.recommendations[0].score.power_complete = Some(true);
    let mut by_power = response.clone();
    by_power.scoring_mode = Some("power".into());
    assert_eq!(by_power.on_ranked_scale().recommendations[0].score.power_score, Some(2.0));
    response.scoring_mode = Some("winrate".into());
    let by_winrate = response.on_ranked_scale();
    assert_eq!(by_winrate.recommendations[0].score.power_score, None);
    assert_eq!(by_winrate.recommendations[0].score.power_complete, None);
}

#[test]
fn the_enemy_team_has_its_own_line_on_both_scales() {
    let mut rec = fixture::<ItemsResponse>("items_post_core").recommendations.remove(0);
    rec.score.power_score = Some(0.3);
    rec.score.power_reasons = serde_json::from_value(json!([
        {"code": "own_power", "delta_power": 0.25},
        {"code": "enemy_power", "delta_power": 0.05},
    ]))
    .expect("power reasons");
    let mapping = fixture::<LiveMapping>("live_mapping_aram_mayhem");
    let pt = Locale::get("pt_br");
    let names = Names { mapping: &mapping, locale: pt };
    let lines: Vec<String> = super::power::power_lines(&rec.score, pt, &names).into_iter().map(|l| l.text).collect();
    assert_eq!(lines, ["No campeão sozinho", "Contra este time inimigo"]);
    let enemy = reason("enemy_mechanics", "Against this enemy team (+0.040 logit)", 0.04);
    assert_eq!(phrase(&enemy, pt, &names), ("Contra este time inimigo".to_owned(), true));
}
