//! What the backend's numbers say of one pick, ready to be shown.

use crate::{
    api::Score,
    i18n::Locale,
    why::{Account, Note, Points, pp_rounds_to_zero},
};

#[derive(Debug, Clone, PartialEq)]
pub struct Scored {
    pub gain: Points,
    /// Where the gain most likely is. `None` without games behind it.
    pub range: Option<(Points, Points)>,
    /// `1.344 jogos`; `None` when nobody was seen with it.
    pub games: Option<String>,
    pub account: Account,
    pub over: Option<Over>,
    pub notes: Vec<Note>,
}

/// The next pick in the backend's order, and the chance of being better than it.
#[derive(Debug, Clone, PartialEq)]
pub struct Over {
    pub name: String,
    pub chance: f64,
    pub gain: Points,
    pub range: Option<(Points, Points)>,
}

fn range(score: &Score) -> Option<(Points, Points)> {
    let (low, high) = score.gain_range()?;
    Points::of(low).zip(Points::of(high))
}

impl Scored {
    /// `next`: the name and score that come right after in the backend's order. `None` when
    /// neither games nor effects back a number.
    pub(super) fn of(score: &Score, next: Option<(String, &Score)>, notes: Vec<Note>, locale: Locale) -> Option<Self> {
        let seen = score.effective_sample_size > 0.0;
        if !seen && pp_rounds_to_zero(score.mechanistic_delta_logit) {
            return None;
        }
        let account = Account::of(score)?;
        let over = next.and_then(|(name, other)| {
            let chance = score.win_probability_over_next.filter(|chance| (0.0..=1.0).contains(chance))?;
            Some(Over { name, chance, gain: Points::of(other.gain())?, range: range(other) })
        });
        Some(Self {
            gain: account.total,
            range: range(score),
            games: seen.then(|| locale.games(score.effective_sample_size)),
            account,
            over,
            notes,
        })
    }
}
