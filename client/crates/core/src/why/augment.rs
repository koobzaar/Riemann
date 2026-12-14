//! The synergies of an augment card.

use super::{Names, Tone, WhyLine, first_letter, logit_pp, phrase::line, power::power_lines, pp_rounds_to_zero};
use crate::{
    api::{AugmentRecommendation, EntityKind, Reason},
    i18n::{Locale, Sign},
};

/// Codes of an item pivot that an augment drives (the pivot is worth naming on the card).
fn augment_driven(code: &str) -> bool {
    const PREFIXES: [&str; 6] = ["mayhem_aug_", "combo_", "weapon_of_destiny", "apex_inventor", "escapade", "adapt"];
    PREFIXES.iter().any(|p| code.starts_with(p)) || matches!(code, "required_by_augment" | "mechanistic_pivot")
}

fn is_ledger_baseline(code: &str) -> bool {
    matches!(code, "own_mechanics" | "reference_context")
}

/// Every synergy that moves an augment's win rate in `pp` (excluding baseline self/reference terms),
/// sorted largest first, for the hover sidebar breakdown.
pub fn augment_synergies(rec: &AugmentRecommendation, locale: Locale, names: &Names<'_>) -> Vec<WhyLine> {
    let mut weighted: Vec<&Reason> = rec
        .score
        .reasons
        .iter()
        .filter(|r| !pp_rounds_to_zero(r.delta_logit) && !is_ledger_baseline(&r.code))
        .collect();
    weighted.sort_by(|a, b| b.delta_logit.abs().total_cmp(&a.delta_logit.abs()).then_with(|| a.code.cmp(&b.code)));
    weighted.iter().map(|r| line(r, locale, names, false)).collect()
}

/// Every synergy that moves an augment card's score, largest first, plus its proven trio,
/// a trap alert and the item it opens.
pub fn augment_reasons(rec: &AugmentRecommendation, locale: Locale, names: &Names<'_>) -> Vec<WhyLine> {
    let reasons = &rec.score.reasons;
    let trio = rec.trio_matches.first();
    let mut weighted: Vec<&Reason> = reasons
        .iter()
        .filter(|r| {
            !pp_rounds_to_zero(r.delta_logit)
                && !is_ledger_baseline(&r.code)
                && !(trio.is_some() && r.code == "empirical_augment_trio")
        })
        .collect();
    weighted.sort_by(|a, b| b.delta_logit.abs().total_cmp(&a.delta_logit.abs()).then_with(|| a.code.cmp(&b.code)));
    let power = rec.score.power_score.is_some();
    // On the power scale the card lists the power terms; the trio and the pivot stay as notes.
    let mut lines: Vec<WhyLine> = if power {
        power_lines(&rec.score, locale, names)
    } else {
        weighted.iter().map(|r| line(r, locale, names, false)).collect()
    };

    if let Some(best) = trio {
        let partners: Vec<String> =
            best.partner_augment_ids.iter().map(|id| names.of(id, EntityKind::Augment).0).collect();
        let joined = partners.join(" + ");
        let key = if best.completed { "why.trio_completes" } else { "why.trio" };
        let weight = reasons.iter().find(|r| r.code == "empirical_augment_trio" && !pp_rounds_to_zero(r.delta_logit));
        let value = match weight {
            Some(r) => logit_pp(locale, r.delta_logit),
            None => format!(
                "{}% · {}",
                locale.number(best.win_rate * 100.0, 0, Sign::Negative),
                locale.number(f64::from(best.games), 0, Sign::Negative)
            ),
        };
        let icon = best.partner_augment_ids.first().and_then(|id| names.of(id, EntityKind::Augment).1);
        let mut trio_line = WhyLine::new(locale.tf(key, &[("partners", &joined)]), value, Tone::Up);
        trio_line.icon_url = icon;
        trio_line.letter = partners.first().map(|p| first_letter(p)).unwrap_or_default();
        match weight.filter(|_| !power) {
            // In magnitude order among the weighted reasons.
            Some(r) => {
                let at = weighted.iter().filter(|w| w.delta_logit.abs() >= r.delta_logit.abs()).count();
                lines.insert(at, trio_line);
            }
            None => lines.push(trio_line),
        }
    }
    if rec.score.is_popular_trap {
        lines.push(WhyLine::new(locale.t("why.trap"), locale.points(rec.score.standardized_wr_delta), Tone::Down));
    }
    if let Some(pivot) = rec.top_item_pivots.first().filter(|p| p.reason_codes.iter().any(|c| augment_driven(c))) {
        let (title, icon) = names.of(&pivot.item_id, EntityKind::Item);
        let shown = if pivot.display_name.is_empty() { title } else { pivot.display_name.clone() };
        lines.push(
            WhyLine::new(locale.tf("why.opens_build", &[("item", &shown)]), "", Tone::Plain).with_icon(icon, &shown),
        );
    }
    lines
}
