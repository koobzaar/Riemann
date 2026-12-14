//! Extra context for a focused card. Power and historical win rate have different units.
use super::rows::RowMaker;
use crate::{api::AugmentRecommendation, i18n::Sign, why::percent};
use serde::Serialize;

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Evidence {
    pub standing: Option<String>,
    pub games: Option<String>,
    pub interval: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_bounds: Option<(f64, f64)>,
    pub chance: Option<String>,
    pub margin: Option<String>,
    pub item: Option<(String, Option<String>)>,
    pub power: Option<(f64, String)>,
}

pub(super) fn evidence(
    rec: &AugmentRecommendation,
    next: Option<&AugmentRecommendation>,
    rows: &RowMaker<'_>,
    inventory: &[String],
    raw_power: Option<f64>,
) -> Evidence {
    let locale = rows.locale;
    let score = &rec.score;
    let sampled = score.effective_sample_size > 0.0;
    let standing = rec
        .champion_rank
        .zip(rec.champion_rank_total)
        .filter(|(r, t)| *r > 0 && r <= t)
        .map(|(r, t)| locale.tf("graph.rank", &[("rank", &r.to_string()), ("total", &t.to_string())]));
    let games = sampled
        .then(|| locale.tf("graph.games", &[("n", &locale.number(score.effective_sample_size, 0, Sign::Negative))]));
    // stats_engine standardizes associations at a 50% baseline (logit zero).
    let delta_pp = |x: f64| 1.0 / (1.0 + (-x).exp()) - 0.5;
    let points = |x: f64| locale.points(delta_pp(x));
    let (lo, hi) = score.association_ci_90_logit;
    let interval =
        (sampled && lo < hi).then(|| locale.tf("graph.interval", &[("low", &points(lo)), ("high", &points(hi))]));
    let interval_bounds = (sampled && lo < hi).then(|| {
        let round1 = |v: f64| (v * 1000.0).round() / 10.0;
        (round1(delta_pp(lo)), round1(delta_pp(hi)))
    });
    let power =
        score.power_score.or(raw_power).filter(|p| p.is_finite()).map(|p| (p, percent(locale, p, Sign::Always)));
    let pair = next.filter(|n| sampled && n.score.effective_sample_size > 0.0);
    let chance = pair.and_then(|n| {
        score.win_probability_over_next.filter(|p| (0.0..=1.0).contains(p)).map(|p| {
            locale.tf("graph.chance", &[("chance", &percent(locale, p, Sign::Negative)), ("name", &n.display_name)])
        })
    });
    let margin = if let Some(p) = score.power_score {
        next.and_then(|n| {
            n.score.power_score.map(|other| {
                locale.tf(
                    "graph.power_lead",
                    &[("name", &n.display_name), ("gap", &percent(locale, p - other, Sign::Always))],
                )
            })
        })
    } else {
        pair.map(|n| {
            locale.tf(
                "graph.lead",
                &[
                    ("name", &n.display_name),
                    ("gap", &locale.points(score.standardized_wr_delta - n.score.standardized_wr_delta)),
                ],
            )
        })
    };
    let item = rec.top_item_pivots.first().filter(|p| !inventory.contains(&p.item_id)).map(|p| {
        let item = rows.item(&p.item_id);
        (if p.display_name.is_empty() { item.name } else { p.display_name.clone() }, item.icon)
    });
    Evidence { standing, games, interval, interval_bounds, chance, margin, item, power }
}
