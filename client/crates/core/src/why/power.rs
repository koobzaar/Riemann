//! The power scale: what a pick adds to the damage the champion deals before dying, as a share
//! of the champion alone, term by term.

use super::{Names, Tone, WhyLine};
use crate::{
    api::{EntityKind, Score},
    i18n::{Locale, Sign, rounds_to_zero},
};

/// A power share as a percentage: `2.164` -> `+216%`, `0.043` -> `+4,3%`.
pub fn percent(locale: Locale, share: f64, sign: Sign) -> String {
    let value = share * 100.0;
    let digits = if value.abs() < 10.0 { 1 } else { 0 };
    format!("{}%", locale.number(value, digits, sign))
}

/// One line per term of the power ledger, largest first, then a note when some effect of the
/// pick is not counted.
pub fn power_lines(score: &Score, locale: Locale, names: &Names<'_>) -> Vec<WhyLine> {
    let mut terms: Vec<_> = score.power_reasons.iter().filter(|r| !rounds_to_zero(r.delta_power * 100.0, 1)).collect();
    terms.sort_by(|a, b| b.delta_power.abs().total_cmp(&a.delta_power.abs()));
    let mut lines: Vec<WhyLine> = terms
        .into_iter()
        .map(|r| {
            let value = percent(locale, r.delta_power, Sign::Always);
            let tone = if r.delta_power > 0.0 { Tone::Up } else { Tone::Down };
            match (r.code.as_str(), r.related_id.as_deref().filter(|id| !id.is_empty())) {
                ("power_with", Some(id)) => {
                    let (name, icon) = names.of(id, r.related_kind.unwrap_or(EntityKind::Item));
                    WhyLine::new(locale.tf("power.with", &[("partner", &name)]), value, tone).with_icon(icon, &name)
                }
                ("own_power", _) => WhyLine::new(locale.t("power.own"), value, tone),
                ("enemy_power", _) => WhyLine::new(locale.t("power.enemies"), value, tone),
                _ => WhyLine::new(locale.t("power.higher_order"), value, tone),
            }
        })
        .collect();
    if score.power_complete == Some(false) {
        lines.push(WhyLine::muted(locale.t("power.incomplete")));
    }
    lines
}
