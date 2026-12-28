//! The gold in hand against a price.

use serde::Serialize;

use super::price::Price;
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

/// `None` for a price that is not known.
pub(super) fn ring(price: Option<Price>, gold: u32) -> Option<u32> {
    price.map(|price| price.held(gold))
}

/// What is missing, in tens: it would change with every minion otherwise.
fn missing(price: Price, gold: u32) -> Option<u32> {
    price.left().checked_sub(gold).filter(|missing| *missing > 0).map(|missing| missing.div_ceil(10).saturating_mul(10))
}

pub(super) fn line(price: Option<Price>, gold: u32, locale: Locale) -> Option<GoldLine> {
    Some(match missing(price?, gold) {
        Some(missing) => {
            GoldLine { text: locale.tf("panel.missing", &[("gold", &whole(locale, missing))]), ready: false }
        }
        None => GoldLine { text: locale.t("panel.ready").to_owned(), ready: true },
    })
}
