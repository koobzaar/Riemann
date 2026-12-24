//! What the backend suggests selling, and what the exchange is worth.

use super::rows::{ItemRow, RowMaker};
use crate::{
    api::{SellSuggestion, SwapTrigger, gain_of},
    why::{Account, Points},
};

#[derive(Debug, Clone, PartialEq)]
pub struct Sale {
    pub sell: ItemRow,
    /// Its `cost` is what is left to pay once the old item is sold.
    pub buy: ItemRow,
    pub trigger: SwapTrigger,
    pub net: Points,
    pub account: Account,
}

/// `None` for a sale whose numbers make no sense.
pub(super) fn sale(suggestion: &SellSuggestion, shop: &[ItemRow], rows: &RowMaker<'_>) -> Option<Sale> {
    let net = Points::of(gain_of(suggestion.score_gain))?;
    let ranked = shop.iter().find(|row| row.id == suggestion.buy_item_id);
    let bought = ranked.cloned().unwrap_or_else(|| rows.item(&suggestion.buy_item_id));
    let account = match ranked.and_then(|row| row.scored.as_ref()) {
        Some(scored) => scored.account.clone(),
        None => Account::of_new_item(Points::of(gain_of(suggestion.replacement_score?))?),
    };
    Some(Sale {
        sell: rows.owned(&suggestion.sell_item_id),
        buy: ItemRow { cost: Some(suggestion.net_gold_cost), ..bought },
        trigger: suggestion.trigger,
        net,
        account: account.after_selling(&suggestion.sell_item_id, net),
    })
}
