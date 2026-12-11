//! The hover of the defense line: damage split, resistances, relative value, penetration.

use super::{Tone, WhyLine, WhySection};
use crate::{
    api::{DefenseMatchup, PlayerStats},
    i18n::{Locale, Sign},
};

/// The hover of the defense line.
pub fn defense_ledger(defense: &DefenseMatchup, stats: Option<&PlayerStats>, locale: Locale) -> Vec<WhySection> {
    let plain = |value: f64, digits: usize| locale.number(value, digits, Sign::Negative);
    let percent = |share: f64| format!("{}%", plain(share * 100.0, 0));
    // One decimal, a trailing ",0" dropped, so live floats (134.69) never read as a change.
    // Decided on the formatted digit (correct rounding, as Python), never on `value * 10`.
    let tenth = |value: f64| plain(value, if format!("{value:.1}").ends_with(".0") { 0 } else { 1 });
    let resist = |key: &str, own: Option<f64>, effective: f64| {
        let value = match own {
            Some(own) => format!("{} → {}", tenth(own), tenth(effective)),
            None => tenth(effective),
        };
        WhyLine::new(locale.t(key), value, Tone::Plain)
    };
    let health = defense.value_health;
    let relative = [
        ("defense.health", crate::api::Defense::Health),
        ("defense.armor", crate::api::Defense::Armor),
        ("defense.magic_resist", crate::api::Defense::MagicResist),
    ]
    .into_iter()
    .map(|(key, kind)| {
        let ratio = defense.value(kind) / health;
        let ratio = if health > 0.0 && ratio.is_finite() { format!("{}×", plain(ratio, 2)) } else { "—".to_owned() };
        WhyLine::new(locale.t(key), ratio, if defense.verdict == Some(kind) { Tone::Up } else { Tone::Plain })
    })
    .collect();
    let mut penetration: Vec<WhyLine> = defense
        .enemies
        .iter()
        .filter_map(|enemy| {
            let parts: Vec<String> = [
                (enemy.armor_pen_pct, "defense.armor", true),
                (enemy.lethality, "defense.lethality", false),
                (enemy.magic_pen_pct, "defense.magic_resist", true),
                (enemy.magic_pen_flat, "defense.flat_mr", false),
            ]
            .into_iter()
            .filter(|(amount, _, _)| *amount != 0.0)
            .map(|(amount, key, share)| {
                let amount = if share { percent(amount) } else { plain(amount, 0) };
                format!("{amount} {}", locale.t(key))
            })
            .collect();
            (!parts.is_empty()).then(|| WhyLine::new(&enemy.display_name, parts.join(" · "), Tone::Plain))
        })
        .collect();
    if penetration.is_empty() {
        penetration.push(WhyLine::muted(locale.t("defense.none")));
    }
    vec![
        WhySection::new(
            locale.t("defense.damage"),
            "",
            vec![
                WhyLine::new(locale.t("defense.physical"), percent(defense.physical_share), Tone::Plain),
                WhyLine::new(locale.t("defense.magic"), percent(1.0 - defense.physical_share), Tone::Plain),
            ],
        ),
        WhySection::new(
            locale.t("defense.resist"),
            "",
            vec![
                resist("defense.armor", stats.map(|s| s.armor), defense.effective_armor),
                resist("defense.magic_resist", stats.map(|s| s.magic_resist), defense.effective_mr),
            ],
        ),
        WhySection::new(locale.t("defense.value"), "", relative),
        WhySection::new(locale.t("defense.penetration"), "", penetration),
    ]
}
