//! What an estimate of Arena stands on.

use super::{
    super::{
        gold::whole,
        why::{Fact, WhyCard, WhyRow},
    },
    Arena,
};
use crate::{
    arena::Choice,
    i18n::Sign,
    why::{Note, Points, Tone},
};

impl Arena<'_> {
    pub(super) fn why(&self, choice: &Choice) -> WhyCard {
        let (l, pen) = (self.pen.l, self.pen);
        let mut facts = Vec::new();
        let mut fact = |key: &str, value: String, tone: Tone| {
            facts.push(Fact { label: l.t(key).to_owned(), value, tone });
        };
        if let Some(rate) = choice.rate {
            fact("arena.top4", pen.percent(rate), Tone::Plain);
            fact("arena.games", whole(l, choice.games), Tone::Plain);
        }
        if let Some(first) = choice.first_place {
            fact("arena.first", pen.percent(first), Tone::Plain);
        }
        if let Some(place) = choice.avg_place {
            fact("arena.place", l.number(place, 1, Sign::Negative), Tone::Plain);
        }
        if let Some((observed, points)) = choice.observed.and_then(|seen| Some((seen, Points::of(seen / 100.0)?))) {
            // The 95% range of the observed gap.
            let half = choice
                .rate
                .filter(|_| choice.games > 0)
                .map(|rate| 196.0 * (rate * (1.0 - rate) / f64::from(choice.games)).max(0.0).sqrt());
            let value = match half {
                Some(half) => {
                    let number = |value| l.number(value, 1, Sign::Always);
                    let (low, high) = (number(observed - half), number(observed + half));
                    l.tf("arena.with_range", &[("value", &points.text(l)), ("low", &low), ("high", &high)])
                }
                None => points.text(l),
            };
            fact("arena.against_peers", value, points.tone());
        }
        let metric = |value: f64| {
            (format!("{}%", l.number(value, 0, Sign::Always)), if value < 0.0 { Tone::Down } else { Tone::Up })
        };
        for (key, value) in [("arena.damage", choice.damage_pct), ("arena.health", choice.ehp_pct)] {
            if value.abs() >= 0.5 {
                let (text, tone) = metric(value);
                fact(key, text, tone);
            }
        }
        if choice.sell.is_some() {
            fact("arena.refund", whole(l, choice.refund), Tone::Plain);
            fact("arena.loss", whole(l, choice.loss), Tone::Plain);
        }
        let basis = match (choice.basis.as_deref(), choice.rate) {
            (Some("empirical"), _) => "arena.basis.games",
            // Shown, but kept out of the estimate: late legendaries are bought in games already won.
            (Some(_), Some(_)) => "arena.basis.reference",
            (Some(_), None) => "arena.basis.no_games",
            (None, _) => "arena.basis.power",
        };
        let (points, tone) = self.value(choice);
        WhyCard {
            total: Some(WhyRow {
                piece: None,
                text: l.t(if choice.top4.is_some() { "arena.unit" } else { "arena.unit_power" }).to_owned(),
                detail: String::new(),
                points,
                tone,
                damage: String::new(),
                bar: (0.0, 0.0),
            }),
            facts,
            notes: vec![
                Note { text: self.reason(choice), tone: Tone::Plain },
                Note { text: l.t(basis).to_owned(), tone: Tone::Muted },
            ],
            ..WhyCard::plain(self.piece(choice), pen)
        }
    }
}
