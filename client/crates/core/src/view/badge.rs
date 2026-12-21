//! The badge over each offered card: its place and standing, a strength bar for how high the
//! augment sits among the champion's augments, its statistics and why it scores.

use serde::Serialize;

use super::DesignRect;
use crate::{
    analysis::{Badge, Offered},
    i18n::{Locale, rounds_to_zero},
    why::{Tone, WhyLine},
};

/// Synergy lines a badge has room for; more collapse into a last "+N" line.
const WHY_LINES: usize = 4;
/// "Top N%" at or below this reads as strong.
const STRONG_TOP: u32 = 15;
const SOLID_TOP: u32 = 45;
const WEAK_TOP: u32 = 65;
/// Right-hand standing in red from here.
const LOW_TOP: u32 = 60;
/// A win-rate loss this large calls the augment weak or tells to avoid it.
const WEAK_DELTA: f64 = -0.015;
const AVOID_DELTA: f64 = -0.025;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BadgeView {
    pub card: DesignRect,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    pub evidence: crate::analysis::Evidence,
    /// Highlight the top-ranked card.
    pub first: bool,
    /// True only when the backend ranked this offer on the power scale.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub power_ranked: bool,
    /// A warning outline: a popular trap.
    pub trap: bool,
    /// `None` when a card is unreadable: the badge shows the standing alone.
    pub rank: Option<(String, Tone)>,
    pub close_call: Option<String>,
    pub value: (String, Tone),
    /// The strength bar's filled share, when the standing is known.
    pub fill: Option<f64>,
    pub stats: Option<(String, Tone)>,
    /// The statistic's label when it is not the win rate (Arena: top 4).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stats_label: Option<String>,
    pub why: Vec<WhyLine>,
}

pub(super) fn badges(offered: &Offered, cards: &[Option<DesignRect>], neutral: bool, locale: Locale) -> Vec<BadgeView> {
    offered
        .badges
        .iter()
        .filter_map(|badge| Some(augment_badge(badge, (*cards.get(badge.position)?)?, neutral, locale)))
        .collect()
}

fn augment_badge(badge: &Badge, card: DesignRect, neutral: bool, locale: Locale) -> BadgeView {
    let first = badge.rank == 1 && !neutral;
    let top = badge.top_percent;
    let rank = (!neutral).then(|| {
        if badge.trap {
            (locale.t("ui.trap_aug").to_owned(), Tone::Down)
        } else if first {
            (locale.t(if badge.power_ranked { "graph.power" } else { "ui.best_aug" }).to_owned(), Tone::Gold)
        } else if badge.wr_delta.is_some_and(|d| d <= AVOID_DELTA) {
            (locale.t("ui.avoid_aug").to_owned(), Tone::Down)
        } else {
            let tone = if badge.rank == 2 { Tone::Plain } else { Tone::Muted };
            (locale.tf("ui.option", &[("rank", &badge.rank.to_string())]), tone)
        }
    });
    let value_tone = match top {
        _ if first => Tone::Bright,
        Some(t) if t <= STRONG_TOP => Tone::Up,
        Some(t) if t >= LOW_TOP => Tone::Down,
        _ => Tone::Muted,
    };
    let value = if badge.reason.is_empty() { badge.name.clone() } else { badge.reason.clone() };
    let stats = (!badge.stats.is_empty()).then(|| {
        let tone = match badge.wr_delta {
            Some(d) if d.is_finite() && !rounds_to_zero(d * 100.0, 1) => {
                if d > 0.0 {
                    Tone::Up
                } else {
                    Tone::Down
                }
            }
            _ => Tone::Zero,
        };
        (badge.wr_delta.map(|d| locale.points(d)).unwrap_or_else(|| badge.stats.clone()), tone)
    });
    BadgeView {
        card,
        name: badge.name.clone(),
        icon: badge.icon.clone(),
        evidence: badge.evidence.clone(),
        first,
        power_ranked: badge.power_ranked,
        trap: badge.trap,
        rank,
        close_call: close_call(badge.close_call && !neutral, locale),
        value: (value, value_tone),
        // A sliver stays visible even for the last place.
        fill: top.map(|t| (f64::from(100u32.saturating_sub(t)) / 100.0).max(0.04)),
        stats,
        stats_label: None,
        why: capped(why_lines(badge, locale)),
    }
}

/// Every synergy that moves the score; without one, a word on the augment's standing.
fn why_lines(badge: &Badge, locale: Locale) -> Vec<WhyLine> {
    if !badge.why.is_empty() {
        return badge.why.clone();
    }
    let (key, tone) = match badge.top_percent {
        None => ("ui.no_synergy", Tone::Muted),
        Some(t) if t <= STRONG_TOP => ("ui.aug_strong", Tone::Up),
        Some(t) if t <= SOLID_TOP => ("ui.aug_solid", Tone::Muted),
        Some(t) if t >= WEAK_TOP || badge.wr_delta.is_some_and(|d| d <= WEAK_DELTA) => ("ui.aug_weak", Tone::Down),
        Some(_) => ("ui.aug_avg", Tone::Muted),
    };
    vec![WhyLine::new(locale.t(key), "", tone)]
}

fn close_call(shown: bool, locale: Locale) -> Option<String> {
    shown.then(|| format!("· {}", locale.t("ui.tie")))
}

fn capped(mut lines: Vec<WhyLine>) -> Vec<WhyLine> {
    if lines.len() > WHY_LINES {
        let hidden = lines.len() - WHY_LINES + 1;
        lines.truncate(WHY_LINES - 1);
        lines.push(WhyLine::muted(format!("+{hidden}")));
    }
    lines
}
