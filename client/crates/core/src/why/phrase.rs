//! One reason as a sentence: the locale's phrase for its code, with the numbers of the
//! backend's message.

use super::{Names, Tone, WhyLine, logit_pp};
use crate::{
    api::{EntityKind, Reason},
    i18n::{Locale, Sign},
};

/// Every decimal number in a backend message, in order (`\d+(?:\.\d+)?`).
fn numbers(message: &str) -> Vec<f64> {
    let bytes = message.as_bytes();
    let mut found = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if !bytes[i].is_ascii_digit() {
            i += 1;
            continue;
        }
        let start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i + 1 < bytes.len() && bytes[i] == b'.' && bytes[i + 1].is_ascii_digit() {
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
        }
        if let Ok(value) = message[start..i].parse::<f64>()
            && value.is_finite()
        {
            found.push(value);
        }
    }
    found
}

/// A count as Python's `int(round(x))`: formatting rounds exact halves to even.
fn count(value: f64) -> String {
    if value.is_finite() { format!("{:.0}", value.max(0.0)) } else { "—".to_owned() }
}

/// The phrase for a reason, and whether a locale phrase (not the raw message) wrote it.
pub fn phrase(reason: &Reason, locale: Locale, names: &Names<'_>) -> (String, bool) {
    let code = reason.code.as_str();
    let found = numbers(&reason.message);
    let first = found.first().copied();
    let negative = reason.delta_logit < 0.0;
    let partner = related(reason).map(|id| names.of(id, reason.related_kind.unwrap_or(EntityKind::Item)).0);
    let key = format!("reason.{code}");
    let plain = |value: f64, digits: usize| locale.number(value, digits, Sign::Negative);
    let written = |text: String| (text, true);

    match code {
        "jaksho_bonus_resists" if found.len() >= 2 => {
            return written(locale.tf(&key, &[("armor", &plain(found[0], 0)), ("mr", &plain(found[1], 0))]));
        }
        "frozen_heart_as_slow"
        | "spirit_visage_shield_heal"
        | "mikael_heavy_cc"
        | "serpent_vs_shields"
        | "antiheal_vs_sustain"
        | "anti_tank_hp"
        | "pen_vs_resists" => {
            if let Some(n) = first {
                return written(locale.tf(&key, &[("count", &count(n))]));
            }
        }
        "dawncore_mana_regen" => {
            if let Some(n) = first {
                let n = count(n);
                return written(if n == "0" {
                    locale.tf("reason.dawncore_mana_regen.none", &[])
                } else {
                    locale.tf(&key, &[("count", &n)])
                });
            }
        }
        "rabadon_ap_scaling" | "ie_crit_scaling" | "high_hp_resist_efficiency" => {
            return written(locale.tf(&if negative { format!("{key}.neg") } else { key.clone() }, &[]));
        }
        "ally_synergy_attack_speed" | "ally_synergy_ability_power" => {
            if let [users, total, ..] = found[..] {
                if users <= 0.05 {
                    return written(locale.tf(&format!("{key}.none"), &[]));
                }
                let digits = if (users - users.round_ties_even()).abs() < 0.05 { 0 } else { 1 };
                let variant = if negative { "few" } else { "many" };
                return written(
                    locale
                        .tf(&format!("{key}.{variant}"), &[("users", &plain(users, digits)), ("total", &count(total))]),
                );
            }
            return written(locale.tf(&key, &[]));
        }
        "apex_inventor_item_haste" if found.len() >= 2 => {
            return written(locale.tf(&key, &[("haste", &plain(found[0], 0)), ("cut", &plain(found[1], 1))]));
        }
        "weapon_of_destiny_first_legendary" => {
            if let Some(tier) = found.last() {
                return written(locale.tf(&key, &[("tier", &plain(*tier, 2))]));
            }
        }
        "crit_overcap_penalty" => {
            if let Some(wasted) = first {
                return written(locale.tf(&key, &[("wasted", &plain(wasted, 1))]));
            }
        }
        "owned_component" => return written(locale.tf(&key, &[("component", &reason.message)])),
        "mechanistic_pivot" => {
            let signal = first.map(|v| locale.number(v, 2, Sign::Always)).unwrap_or_default();
            return written(locale.tf(&key, &[("signal", &signal)]));
        }
        "weapon_of_destiny_locked_synergy" | "empirical_augment_trio" | "mechanics_with" => {
            if let Some(partner) = &partner {
                return written(locale.tf(&key, &[("partner", partner)]));
            }
        }
        _ => {}
    }
    // Every other code with a phrase that needs no number (curated combos included).
    if let Some(text) = locale.lookup(&key).filter(|text| !text.contains('{')) {
        return written(text.to_owned());
    }
    if let Some(partner) = partner {
        return written(locale.tf("why.pairs_with", &[("partner", &partner)]));
    }
    let message = if reason.message.is_empty() { reason.code.clone() } else { reason.message.clone() };
    (message, false)
}

pub(super) fn line(reason: &Reason, locale: Locale, names: &Names<'_>, context: bool) -> WhyLine {
    let (text, known) = phrase(reason, locale, names);
    let (value, tone) = if context {
        (String::new(), Tone::Muted)
    } else {
        (logit_pp(locale, reason.delta_logit), Tone::of_pp(reason.delta_logit))
    };
    let mut out = WhyLine::new(text, value, tone);
    if let Some(id) = related(reason) {
        let (name, icon) = names.of(id, reason.related_kind.unwrap_or(EntityKind::Item));
        out = out.with_icon(icon, &name);
    }
    if !known {
        out.code.clone_from(&reason.code);
    }
    out
}

/// The entity a reason names; an empty id names none.
pub(super) fn related(reason: &Reason) -> Option<&str> {
    reason.related_id.as_deref().filter(|id| !id.is_empty())
}
