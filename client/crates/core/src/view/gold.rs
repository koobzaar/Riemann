//! The gold in hand against a price.

use serde::Serialize;

use crate::i18n::{Locale, Sign};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GoldLine {
    pub text: String,
    /// The gold is there.
    pub ready: bool,
}

pub(super) fn whole(locale: Locale, gold: u32) -> String {
    locale.number(f64::from(gold), 0, Sign::Negative)
}

/// The share of `cost` that `gold` pays, in percent.
pub(super) fn ring(cost: Option<u32>, gold: u32) -> Option<u32> {
    let cost = u64::from(cost?);
    let paid = (u64::from(gold) * 100).checked_div(cost).unwrap_or(100).min(100);
    u32::try_from(paid).ok()
}

/// What is missing, in tens: it would change with every minion otherwise.
pub(super) fn missing(cost: u32, gold: u32) -> Option<u32> {
    cost.checked_sub(gold).filter(|missing| *missing > 0).map(|missing| missing.div_ceil(10).saturating_mul(10))
}

pub(super) fn line(cost: Option<u32>, gold: u32, locale: Locale) -> Option<GoldLine> {
    Some(match missing(cost?, gold) {
        Some(missing) => {
            GoldLine { text: locale.tf("panel.missing", &[("gold", &whole(locale, missing))]), ready: false }
        }
        None => GoldLine { text: locale.t("panel.ready").to_owned(), ready: true },
    })
}
