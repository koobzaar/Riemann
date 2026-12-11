//! The defense verdict of a Mayhem matchup: "Defense · Armor > Health (1,7×)", the three chips
//! of value per gold relative to Health, and the hover ledger.

use super::rows::{ItemRow, Ledger, RowMaker};
use crate::{
    api::{Defense, DefenseMatchup, PlayerStats},
    i18n::{Locale, Sign},
    why::defense_ledger,
};

#[derive(Debug, Clone, PartialEq)]
pub struct DefenseChip {
    pub item: ItemRow,
    /// Value per gold relative to Health: `1,7×`.
    pub ratio: String,
    /// The largest, or within 5% of it.
    pub best: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DefenseSummary {
    pub line: String,
    pub summary: String,
    pub context: String,
    pub chips: Vec<DefenseChip>,
    pub ledger: Ledger,
}

const KINDS: [Defense; 3] = [Defense::Armor, Defense::MagicResist, Defense::Health];

fn basic_item(kind: Defense) -> &'static str {
    match kind {
        Defense::Armor => "cloth_armor",
        Defense::MagicResist => "null_magic_mantle",
        Defense::Health => "ruby_crystal",
    }
}

fn word(kind: Defense, locale: Locale) -> &'static str {
    locale.t(match kind {
        Defense::Armor => "defense.armor",
        Defense::MagicResist => "defense.magic_resist",
        Defense::Health => "defense.health",
    })
}

/// Less than 5% apart. Exactly 5% is not a tie, also through float noise (0.0002 vs 0.00019).
fn tie(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.05 * a.max(b) * (1.0 - 1e-9)
}

/// `None` when the backend sent no usable values: Health is the unit every ratio divides by.
pub(super) fn summary(
    defense: &DefenseMatchup,
    stats: Option<&PlayerStats>,
    rows: &RowMaker<'_>,
) -> Option<DefenseSummary> {
    let locale = rows.locale;
    let health = defense.value_health;
    let values = KINDS.map(|kind| defense.value(kind));
    if values.iter().any(|v| !v.is_finite() || *v < 0.0) || health == 0.0 {
        return None;
    }
    let ratio = |a: f64, b: f64| format!("{}×", locale.number(a / b, 1, Sign::Negative));
    let resistance = if defense.value_armor >= defense.value_mr { Defense::Armor } else { Defense::MagicResist };
    let resist = defense.value(resistance);
    let (res_word, health_word) = (word(resistance, locale), word(Defense::Health, locale));
    let verdict = if tie(resist, health) {
        format!("{res_word} ≈ {health_word}")
    } else if resist > health {
        format!("{res_word} > {health_word} ({})", ratio(resist, health))
    } else if resist > 0.0 {
        format!("{health_word} > {res_word} ({})", ratio(health, resist))
    } else {
        format!("{health_word} > {res_word}")
    };
    let top = values.iter().copied().fold(0.0, f64::max);
    let chips = KINDS
        .iter()
        .zip(values)
        .map(|(&kind, value)| DefenseChip {
            item: ItemRow { name: word(kind, locale).to_owned(), ..rows.item(basic_item(kind)) },
            ratio: ratio(value, health),
            best: value == top || tie(top, value),
        })
        .collect();
    let leader = if resist >= health { res_word } else { health_word };
    let summary = if tie(resist, health) {
        locale.tf("graph.tie", &[("a", res_word), ("b", health_word)])
    } else if tie(defense.value_armor, defense.value_mr) && resist > health {
        locale.tf("graph.tie", &[("a", word(Defense::Armor, locale)), ("b", word(Defense::MagicResist, locale))])
    } else {
        locale.tf("graph.best", &[("stat", leader)])
    };
    let ledger = defense_ledger(defense, stats, locale);
    let (kind, own, effective) = if resistance == Defense::Armor {
        (res_word, stats.map(|s| s.armor), defense.effective_armor)
    } else {
        (res_word, stats.map(|s| s.magic_resist), defense.effective_mr)
    };
    let number = |v: f64| locale.number(v, 1, Sign::Negative);
    let before = own.map(|v| format!("{} → ", number(v))).unwrap_or_default();
    let context = locale.tf(
        "graph.pen",
        &[
            ("share", &locale.number(defense.physical_share * 100.0, 0, Sign::Negative)),
            ("stat", kind),
            ("value", &format!("{before}{}", number(effective))),
        ],
    );
    Some(DefenseSummary {
        summary,
        context,
        line: format!("{} · {verdict}", locale.t("defense.defense")),
        chips,
        ledger: Ledger { score: String::new(), sections: ledger },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::LiveMapping;

    fn defense(armor: f64, mr: f64, health: f64) -> DefenseMatchup {
        DefenseMatchup {
            verdict: Some(Defense::Armor),
            value_health: health,
            value_armor: armor,
            value_mr: mr,
            physical_share: 0.6,
            effective_armor: 100.0,
            effective_mr: 50.0,
            enemies: Vec::new(),
        }
    }

    #[test]
    fn verdict_line_and_the_five_percent_tie() {
        let mapping: LiveMapping = serde_json::from_value(serde_json::json!(
            {"snapshot_id": "s", "champions": {}, "items": {}, "non_build_items": []}
        ))
        .expect("mapping");
        let rows = RowMaker::new(&mapping, Locale::get("pt_br"));
        let line = |a, m, h| summary(&defense(a, m, h), None, &rows).map(|s| s.line);
        assert_eq!(line(1.7, 1.0, 1.0).as_deref(), Some("Defesa · Armadura > Vida (1,7×)"));
        assert_eq!(line(0.5, 0.75, 1.0).as_deref(), Some("Defesa · Vida > RM (1,3×)"));
        assert_eq!(line(1.04, 0.2, 1.0).as_deref(), Some("Defesa · Armadura ≈ Vida"), "4% apart");
        assert_eq!(line(1.0, 0.2, 0.95).as_deref(), Some("Defesa · Armadura > Vida (1,1×)"), "exactly 5% below");
        assert_eq!(line(0.0, 0.0, 1.0).as_deref(), Some("Defesa · Vida > Armadura"), "no resistance value");
        assert_eq!(line(1.0, 1.0, 0.0), None, "Health is the unit");
        assert_eq!(line(f64::NAN, 1.0, 1.0), None);
        let best: Vec<bool> =
            summary(&defense(1.0, 0.97, 0.5), None, &rows).expect("valid").chips.iter().map(|c| c.best).collect();
        assert_eq!(best, [true, true, false], "armor and MR tie at the top");
    }
}
