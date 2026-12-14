//! The full ledger of an item's score: statistics, mechanics (in pp), total, mechanical power,
//! confidence, context.

use super::{
    Names, Tone, WhyLine, WhySection, logit_pp,
    phrase::{line, related},
    power::{percent as power_percent, power_lines},
    pp_rounds_to_zero,
};
use crate::{
    api::{CorroborationStatus, EntityKind, Evidence, ItemRecommendation, Reason},
    i18n::{Locale, Sign},
};

const WOD_CODES: [&str; 5] = [
    "weapon_of_destiny_first_item",
    "weapon_of_destiny_class_fit",
    "weapon_of_destiny_penetration_first",
    "weapon_of_destiny_first_legendary",
    "weapon_of_destiny_locked_synergy",
];

/// Every term of an item's score: statistics, mechanics, total, confidence and context.
pub fn item_ledger(
    rec: &ItemRecommendation,
    other: Option<&ItemRecommendation>,
    rank: usize,
    slot: Option<u32>,
    locale: Locale,
    names: &Names<'_>,
) -> Vec<WhySection> {
    item_ledger_with_power(rec, other, rank, slot, locale, names, None)
}

/// Full item ledger, optionally including per-partner mechanical power lines when ranked by win rate.
pub fn item_ledger_with_power(
    rec: &ItemRecommendation,
    other: Option<&ItemRecommendation>,
    rank: usize,
    slot: Option<u32>,
    locale: Locale,
    names: &Names<'_>,
    raw_power: Option<(f64, &[WhyLine])>,
) -> Vec<WhySection> {
    let score = &rec.score;
    let pp = |logit: f64| logit_pp(locale, logit);
    let plain_pp = |logit: f64| locale.tf("flow.points", &[("value", &locale.number(logit * 25.0, 1, Sign::Negative))]);
    let (stat, mech) = (score.association_mean_logit, score.mechanistic_delta_logit);

    let slot_text = slot.filter(|s| *s > 0).map(|s| s.to_string());
    let place = match (rec.evidence, &slot_text) {
        (Some(Evidence::Slot), Some(s)) => locale.tf("ledger.where_slot", &[("slot", s)]),
        (Some(Evidence::Slot), None) => locale.tf("ledger.where_the_slot", &[]),
        (Some(Evidence::AllFallback), _) => locale.tf("ledger.where_all", &[]),
        (Some(Evidence::Pivot), _) => locale.tf("ledger.where_pivot", &[]),
        (Some(Evidence::Other) | None, _) => String::new(),
    };
    let headline =
        [locale.t("ledger.win_rate").to_owned(), place, "·".to_owned(), locale.games(score.effective_sample_size)]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
    let (low, high) = score.association_ci_90_logit;
    let statistics = WhySection::new(
        locale.t("ledger.statistics"),
        pp(stat),
        vec![
            WhyLine::new(headline, pp(stat), Tone::of_pp(stat)),
            WhyLine::muted(locale.tf(
                "ledger.interval",
                &[
                    ("points", &locale.points(score.standardized_wr_delta)),
                    ("low", &pp(low)),
                    ("high", &pp(high)),
                    ("prior", &pp(score.prior_mean_logit)),
                ],
            )),
        ],
    );

    // A term that rounds to 0.0 pp does not get its own line; together they show as
    // "Smaller effects" when their sum does not round to 0.0 pp, so the lines add up.
    let shown = |r: &&Reason| !pp_rounds_to_zero(r.delta_logit);
    let mut weighted: Vec<&Reason> = score.reasons.iter().filter(shown).collect();
    let small: f64 = score.reasons.iter().filter(|r| pp_rounds_to_zero(r.delta_logit)).map(|r| r.delta_logit).sum();
    // Weapon of Destiny first, then synergies with a partner, then matchup/scaling, then baseline adjustment.
    weighted.sort_by_key(|r| match r.code.as_str() {
        code if WOD_CODES.contains(&code) => 0,
        _ if related(r).is_some() => 1,
        "apex_inventor_item_haste" => 2,
        "crit_overcap_penalty" => 3,
        "own_mechanics" => 5,
        "reference_context" => 6,
        _ => 4,
    });
    let mut lines: Vec<WhyLine> = weighted.iter().map(|r| line(r, locale, names, false)).collect();
    if !pp_rounds_to_zero(small) {
        lines.push(WhyLine::new(locale.t("ledger.smaller_effects"), pp(small), Tone::of_pp(small)));
    }
    if lines.is_empty() {
        lines.push(WhyLine::muted(locale.t("ledger.no_mechanics")));
    }
    let mechanics = WhySection::new(locale.t("ledger.mechanics"), pp(mech), lines);
    let total = WhySection::new(
        locale.t("ledger.total"),
        format!("{} + {} = {}", pp(stat), pp(mech), pp(score.composite_score)),
        Vec::new(),
    );

    let mut confidence = Vec::new();
    if let Some(other) = other {
        let gap = score.composite_score - other.score.composite_score;
        let other_name = names.of(&other.item_id, EntityKind::Item).0;
        let key = if rank == 1 { "ledger.margin_over" } else { "ledger.gap_to" };
        confidence.push(WhyLine::new(locale.tf(key, &[("name", &other_name)]), pp(gap), Tone::of_pp(gap)));
    }
    confidence.push(WhyLine::new(
        locale.t("ledger.bias"),
        format!("±{}", plain_pp(score.bias_sensitivity_bound)),
        Tone::Plain,
    ));
    if score.is_bias_robust_on_means == Some(false) {
        confidence.push(WhyLine::new(locale.t("ledger.close_call"), "≈", Tone::Tie));
    }
    let (env_low, env_high) = score.sensitivity_envelope_logit;
    confidence.push(WhyLine::new(
        locale.t("ledger.envelope"),
        locale.tf("ledger.range", &[("low", &pp(env_low)), ("high", &pp(env_high))]),
        Tone::Plain,
    ));
    let corroboration = &score.corroboration;
    let verdict = match corroboration.status {
        CorroborationStatus::NoSecondary => None,
        CorroborationStatus::Aligned => Some(("ledger.agree", Tone::Up)),
        CorroborationStatus::Divergent => Some(("ledger.disagree", Tone::Down)),
    };
    match verdict {
        None => confidence.push(WhyLine::muted(locale.t("ledger.no_secondary"))),
        Some((word, tone)) => {
            let checked = corroboration.secondary_sources_checked.to_string();
            let text = match corroboration.max_source_disagreement_logit {
                Some(spread) => {
                    locale.tf("ledger.secondary_spread", &[("count", &checked), ("spread", &plain_pp(spread))])
                }
                None => locale.tf("ledger.secondary", &[("count", &checked)]),
            };
            confidence.push(WhyLine::new(text, locale.t(word), tone));
        }
    }

    let mut context: Vec<WhyLine> =
        score.reasons.iter().filter(|r| r.delta_logit == 0.0).map(|r| line(r, locale, names, true)).collect();
    let metrics = &rec.physical_metrics;
    let percent = |v: f64| locale.number(v * 100.0, 0, Sign::Negative);
    if metrics.usable_crit_added != 0.0 || metrics.wasted_crit_added != 0.0 {
        context.push(WhyLine::muted(locale.tf(
            "ledger.crit",
            &[("usable", &percent(metrics.usable_crit_added)), ("wasted", &percent(metrics.wasted_crit_added))],
        )));
    }
    if let Some(seconds) = metrics.effective_cooldown_s {
        context.push(WhyLine::muted(
            locale.tf("ledger.cooldown", &[("seconds", &locale.number(seconds, 1, Sign::Negative))]),
        ));
    }
    if let Some(bound) = metrics.weapon_of_destiny_bound_item.as_deref().filter(|id| !id.is_empty()) {
        let (name, icon) = names.of(bound, EntityKind::Item);
        context.push(WhyLine::muted(locale.tf("ledger.wod_bound", &[("item", &name)])).with_icon(icon, &name));
    }
    if let Some(augment) = rec.augment_id.as_deref().filter(|id| !id.is_empty()) {
        let (name, icon) = names.of(augment, EntityKind::Augment);
        context.push(WhyLine::muted(locale.tf("ledger.lifter", &[("augment", &name)])).with_icon(icon, &name));
    }
    if rec.required_by_augment {
        context.push(WhyLine::muted(locale.t("ledger.required")));
    }
    context.extend(rec.warnings.iter().map(WhyLine::muted));
    if rec.warnings.is_empty() {
        context.push(WhyLine::muted(locale.t("ledger.no_warnings")));
    }

    let context = WhySection::new(locale.t("ledger.context"), "", context);
    // On the power scale the pick is ranked by power: its ledger leads, the win rate stays as
    // information, and the win-rate mechanics and confidence of the other scale step aside.
    if let Some(power) = score.power_score {
        let mut margin = Vec::new();
        if let Some((other, other_power)) = other.and_then(|o| o.score.power_score.map(|p| (o, p))) {
            let gap = power - other_power;
            let other_name = names.of(&other.item_id, EntityKind::Item).0;
            let key = if rank == 1 { "ledger.margin_over" } else { "ledger.gap_to" };
            margin.push(WhyLine::new(
                locale.tf(key, &[("name", &other_name)]),
                power_percent(locale, gap, Sign::Always),
                if gap > 0.0 { Tone::Up } else { Tone::Down },
            ));
        }
        let mut sections = vec![WhySection::new(
            locale.t("power.title"),
            power_percent(locale, power, Sign::Always),
            power_lines(score, locale, names),
        )];
        if !margin.is_empty() {
            sections.push(WhySection::new(locale.t("ledger.confidence"), "", margin));
        }
        sections.extend([statistics, context]);
        return sections;
    }

    let mut sections = vec![statistics, mechanics, total];
    if let Some((total_power, p_lines)) = raw_power.filter(|(p, lines)| p.is_finite() && !lines.is_empty()) {
        sections.push(WhySection::new(
            locale.t("power.breakdown"),
            power_percent(locale, total_power, Sign::Always),
            p_lines.to_vec(),
        ));
    }
    sections.push(WhySection::new(locale.t("ledger.confidence"), "", confidence));
    sections.push(context);
    sections
}
