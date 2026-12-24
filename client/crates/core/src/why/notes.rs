//! Facts about a pick that move no number of its account.

use std::collections::BTreeMap;

use serde::Serialize;

use super::{Cause, Names, Points, Tone, phrase::phrase};
use crate::{
    api::{AugmentRecommendation, CorroborationStatus, EntityKind, Evidence, ItemRecommendation, Score, gain_of},
    i18n::{Locale, Sign},
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Note {
    pub text: String,
    pub tone: Tone,
}

impl Note {
    fn new(text: impl Into<String>, tone: Tone) -> Self {
        Self { text: text.into(), tone }
    }
}

pub fn item_notes(rec: &ItemRecommendation, names: &Names<'_>) -> Vec<Note> {
    let locale = names.locale;
    let metrics = &rec.physical_metrics;
    let mut notes = overflow(&metrics.converted_overflow_stats, locale);
    let converted = !notes.is_empty();
    if !converted && metrics.wasted_crit_added > 0.0 {
        let wasted = locale.number(metrics.wasted_crit_added * 100.0, 0, Sign::Negative);
        notes.push(Note::new(locale.tf("why.wasted_crit", &[("wasted", &wasted)]), Tone::Down));
    }
    let seconds = |value: f64| locale.number(value, 1, Sign::Negative);
    match (metrics.base_cooldown_s, metrics.effective_cooldown_s) {
        (Some(base), Some(now)) if base.is_finite() && now.is_finite() && base - now >= 0.05 => {
            let text = locale.tf("why.cooldown_cut", &[("base", &seconds(base)), ("now", &seconds(now))]);
            notes.push(Note::new(text, Tone::Plain));
        }
        (_, Some(now)) if now.is_finite() => {
            notes.push(Note::new(locale.tf("why.cooldown", &[("now", &seconds(now))]), Tone::Plain));
        }
        _ => {}
    }
    if let Some(bound) = metrics.weapon_of_destiny_bound_item.as_deref().filter(|id| !id.is_empty()) {
        let item = names.of(bound, EntityKind::Item).0;
        notes.push(Note::new(locale.tf("why.weapon_bound", &[("item", &item)]), Tone::Plain));
    }
    if let Some(augment) = rec.augment_id.as_deref().filter(|id| !id.is_empty()) {
        let key = if rec.required_by_augment { "why.required_by" } else { "why.lifted_by" };
        let augment = names.of(augment, EntityKind::Augment).0;
        notes.push(Note::new(locale.tf(key, &[("augment", &augment)]), Tone::Plain));
    }
    score_notes(&rec.score, converted, names, &mut notes);
    if rec.evidence == Some(Evidence::AllFallback) && rec.score.effective_sample_size > 0.0 {
        notes.push(Note::new(locale.t("why.any_point"), Tone::Muted));
    }
    // A warning the catalog has no words for is the backend talking to itself.
    notes.extend(
        rec.warnings
            .iter()
            .filter_map(|code| locale.lookup(&format!("why.warning.{code}")))
            .map(|text| Note::new(text, Tone::Tie)),
    );
    notes
}

pub fn augment_notes(rec: &AugmentRecommendation, names: &Names<'_>) -> Vec<Note> {
    let locale = names.locale;
    let mut notes = overflow(&rec.physical_metrics.converted_overflow_stats, locale);
    let converted = !notes.is_empty();
    if rec.physical_metrics.usable_crit_added > 0.0 {
        let crit = locale.number(rec.physical_metrics.usable_crit_added * 100.0, 0, Sign::Negative);
        notes.push(Note::new(locale.tf("why.crit", &[("crit", &crit)]), Tone::Plain));
    }
    score_notes(&rec.score, converted, names, &mut notes);
    notes
}

/// What the crit chance above 100% turns into.
fn overflow(converted: &BTreeMap<String, f64>, locale: Locale) -> Vec<Note> {
    converted
        .iter()
        .filter(|(_, value)| value.is_finite() && **value > 0.0)
        .filter_map(|(stat, value)| {
            let key = format!("why.overflow.{stat}");
            locale.lookup(&key)?;
            let value = if stat.ends_with("_fraction") { value * 100.0 } else { *value };
            Some(Note::new(locale.tf(&key, &[("value", &locale.number(value, 0, Sign::Negative))]), Tone::Up))
        })
        .collect()
}

fn score_notes(score: &Score, converted: bool, names: &Names<'_>, notes: &mut Vec<Note>) {
    let locale = names.locale;
    let facts = score.reasons.iter().filter(|reason| {
        // A cause of the account that came to nothing is no fact of its own.
        reason.delta_logit == 0.0 && matches!(Cause::of(reason), Cause::Rule(_))
            // Said already, by the overflow and by the item's own line.
            && !(converted && reason.code == "excess_crit_converted")
            && !matches!(reason.code.as_str(), "required_by_augment" | "popular_trap")
    });
    notes.extend(facts.filter_map(|reason| {
        let (text, known) = phrase(reason, names);
        known.then(|| Note::new(text, Tone::Plain))
    }));
    if score.is_popular_trap {
        notes.push(Note::new(locale.t("why.trap"), Tone::Down));
    }
    let (low, high) = score.sensitivity_envelope_logit;
    if let Some((low, high)) = Points::of(gain_of(low)).zip(Points::of(gain_of(high))).filter(|(low, high)| low < high)
    {
        let text = locale.tf("why.worst_and_best", &[("low", &low.text(locale)), ("high", &high.text(locale))]);
        notes.push(Note::new(text, Tone::Muted));
    }
    let sources = &score.corroboration;
    let checked = sources.secondary_sources_checked.to_string();
    match sources.status {
        CorroborationStatus::NoSecondary => {}
        CorroborationStatus::Aligned => {
            notes.push(Note::new(locale.tf("why.sources_agree", &[("count", &checked)]), Tone::Muted));
        }
        CorroborationStatus::Divergent => {
            let gap = sources.max_source_disagreement_logit.and_then(|logit| Points::of(gain_of(logit.abs())));
            let text = match gap {
                Some(gap) => locale.tf("why.sources_differ_by", &[("gap", &gap.size(locale))]),
                None => locale.t("why.sources_differ").to_owned(),
            };
            notes.push(Note::new(text, Tone::Tie));
        }
    }
    if score.power_complete == Some(false) {
        notes.push(Note::new(locale.t("why.damage_incomplete"), Tone::Muted));
    }
}
