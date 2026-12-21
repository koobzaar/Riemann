//! The cards on screen: their titles (known, corrected or read) resolved to catalog entries,
//! then ranked by `/v1/recommend/augments`.

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

use super::{AnalysisError, Current, Work, WorkCard, WorkOffer, rows::RowMaker, same_snapshot};
use crate::{
    api::{AugmentRecommendation, AugmentsRequest, Context, LiveMapping, ResolveRequest},
    i18n::Sign,
    source::{Backend, SourceError, TitleReader},
    why::{WhyLine, augment_reasons, percent, power_lines, pp_rounds_to_zero},
};

/// What a card resolved to: `(canonical id, display name)`; `None` when unreadable.
pub type CardTitle = Option<(String, String)>;

/// The overlay's longest title is far below this; a longer read is noise.
const MAX_TITLE_CHARS: usize = 160;
/// Augments a match takes.
const MAX_AUGMENTS: usize = 4;

#[derive(Debug, Clone, PartialEq)]
pub struct Badge {
    pub evidence: super::Evidence,
    /// Card index, left to right.
    pub position: usize,
    pub rank: usize,
    pub name: String,
    pub icon: Option<String>,
    /// True only when the backend ranked this offer on the power scale.
    pub power_ranked: bool,
    /// Where it stands among the champion's augments: `Top 12%` or "few games".
    pub reason: String,
    pub close_call: bool,
    pub top_percent: Option<u32>,
    pub why: Vec<WhyLine>,
    pub stats: String,
    pub wr_delta: Option<f64>,
    pub trap: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OfferStatus {
    Ready,
    SomeUnreadable,
    CheckTitles,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Offered {
    pub titles: Vec<CardTitle>,
    pub badges: Vec<Badge>,
    /// A card is unreadable: badges show standings only, since it could be the best.
    pub partial: bool,
    pub status: OfferStatus,
    /// The backend failed: the cards stand without a ranking.
    pub backend: Option<BackendFailure>,
    /// Cards whose title the backend failed to resolve, and how: read, so not read again.
    pub failed: Vec<(usize, BackendFailure)>,
    /// What was read or typed on each card left without a title: the player corrects it.
    pub read: Vec<Option<String>>,
}

/// One card's outcome: the text read or typed on it, and what that came to.
struct Resolved {
    text: Option<String>,
    outcome: Result<Outcome, AnalysisError>,
}

enum Outcome {
    /// Its title; `None` when unreadable.
    Title(CardTitle),
    /// The backend failed on its text.
    Failed(BackendFailure),
}

/// Every card's outcome, each on its own: one card the backend failed on leaves the others'
/// titles, and its own text, for the player to correct.
struct Settled {
    cards: Vec<(Option<String>, CardTitle)>,
    failure: Option<BackendFailure>,
    failed: Vec<(usize, BackendFailure)>,
}

impl Settled {
    /// A newer state or catalog is a new analysis, not a failed card.
    fn of(resolved: Vec<Resolved>) -> Result<Self, AnalysisError> {
        let mut settled = Self { cards: Vec::with_capacity(resolved.len()), failure: None, failed: Vec::new() };
        for (index, Resolved { text, outcome }) in resolved.into_iter().enumerate() {
            let title = match outcome? {
                Outcome::Title(title) => title,
                Outcome::Failed(failure) => {
                    settled.failure = worst(settled.failure, failure);
                    settled.failed.push((index, failure));
                    None
                }
            };
            settled.cards.push((text, title));
        }
        Ok(settled)
    }

    fn ids(&self) -> Vec<String> {
        self.cards.iter().filter_map(|(_, title)| title.as_ref()).map(|(id, _)| id.clone()).collect()
    }

    fn offered(self, partial: bool, status: OfferStatus) -> Offered {
        let read = self.cards.iter().map(|(text, title)| text.clone().filter(|_| title.is_none())).collect();
        let titles = self.cards.into_iter().map(|(_, title)| title).collect();
        Offered { titles, badges: Vec::new(), partial, status, backend: self.failure, failed: self.failed, read }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendFailure {
    /// It may answer later: the engine asks again soon.
    Retry,
    /// It broke its contract, or refused the request itself (a wrong address answers 404),
    /// and would do it again.
    Broken,
}

impl BackendFailure {
    pub fn of(error: &SourceError) -> Self {
        match error {
            SourceError::Invalid(_) => Self::Broken,
            // A client error stays one, except a timeout or a rate limit.
            SourceError::Status(status @ 400..=499) if !matches!(status, 408 | 429) => Self::Broken,
            SourceError::Status(_) | SourceError::Timeout | SourceError::Unavailable(_) => Self::Retry,
        }
    }
}

/// Turns the cards' titles into catalog entries for one analysis.
#[derive(Clone, Copy)]
struct Resolver<'a> {
    work: &'a Work,
    backend: &'a dyn Backend,
    reader: &'a dyn TitleReader,
    mapping: &'a LiveMapping,
    current: Current<'a>,
}

impl Resolver<'_> {
    /// Every card at once: each card still to read gets its own thread but the last, which
    /// runs on this one; known cards need none.
    fn each(self, cards: &[WorkCard]) -> Vec<Resolved> {
        let last = cards.iter().rposition(|card| !matches!(card, WorkCard::Known(..)));
        std::thread::scope(|scope| {
            let running: Vec<_> = cards
                .iter()
                .enumerate()
                .map(|(index, card)| match card {
                    WorkCard::Known(..) => None,
                    _ if Some(index) == last => None,
                    _ => Some(super::spawn(scope, "card", move || self.resolve(card))),
                })
                .collect();
            let mut here = last.map(|index| self.resolve(&cards[index]));
            cards
                .iter()
                .zip(running)
                .map(|(card, job)| match job {
                    Some(Ok(job)) => super::join(job),
                    Some(Err(error)) => Resolved { text: None, outcome: Err(error) },
                    None if matches!(card, WorkCard::Known(..)) => self.resolve(card),
                    None => here.take().unwrap_or_else(|| unreachable!("one card runs here")),
                })
                .collect()
        })
    }

    fn resolve(self, card: &WorkCard) -> Resolved {
        let (text, typed) = match card {
            WorkCard::Known(id, name) => {
                return Resolved { text: None, outcome: Ok(Outcome::Title(Some((id.clone(), name.clone())))) };
            }
            WorkCard::Refused(text) => {
                return Resolved { text: Some(text.clone()), outcome: Ok(Outcome::Failed(BackendFailure::Broken)) };
            }
            WorkCard::Changed(title, before) => {
                let read = self.resolve(&WorkCard::Unread(Arc::clone(title)));
                return match read.outcome {
                    Ok(Outcome::Title(Some(_))) | Err(_) => read,
                    Ok(Outcome::Title(None) | Outcome::Failed(_)) => self.resolve(before),
                };
            }
            WorkCard::Corrected(text) => (text.clone(), true),
            WorkCard::Read(card) => (card.title.clone(), false),
            // An unreadable card is read again from a later frame; the controls window says
            // why the reader fails.
            WorkCard::Unread(title) => match self.reader.read(&riemann_vision::ocr_input(title)) {
                Ok(text) => (text, false),
                Err(
                    SourceError::Unavailable(_)
                    | SourceError::Timeout
                    | SourceError::Status(_)
                    | SourceError::Invalid(_),
                ) => {
                    return Resolved { text: None, outcome: Ok(Outcome::Title(None)) };
                }
            },
        };
        let text: String = text.trim().chars().take(MAX_TITLE_CHARS).collect();
        if text.is_empty() {
            return Resolved { text: None, outcome: Ok(Outcome::Title(None)) };
        }
        let outcome = match self.lookup(&text, typed) {
            Ok(title) => Ok(Outcome::Title(title)),
            Err(AnalysisError::Source(error)) => Ok(Outcome::Failed(BackendFailure::of(&error))),
            Err(error) => Err(error),
        };
        Resolved { text: Some(text), outcome }
    }

    fn lookup(self, text: &str, typed: bool) -> Result<CardTitle, AnalysisError> {
        let text = text.to_owned();
        // The screen shows the game's language; the player may type in their own.
        let reading = self.work.reading.backend();
        let player = self.work.locale.backend();
        let languages: &[&str] = if typed && player != reading { &[reading, player] } else { &[reading] };
        if let Some(exact) = languages.iter().find_map(|locale| self.mapping.augment_titled(locale, &text)) {
            return Ok(Some(exact));
        }
        self.current.check()?;
        // The backend matches an augment in every language at once.
        self.ask(if typed { "auto" } else { reading }, &text)
    }

    /// The backend's fuzzy match, for a read with a typo or a lost accent.
    fn ask(self, locale: &str, text: &str) -> Result<CardTitle, AnalysisError> {
        let request = ResolveRequest { mode: self.work.game.mode, locale, text };
        let resolved = self.backend.resolve_augment(&request)?;
        let snapshot = resolved.snapshot_id.as_deref().ok_or_else(|| contract("a resolve names no snapshot"))?;
        same_snapshot(&self.mapping.snapshot_id, snapshot)?;
        Ok(resolved.into_match())
    }
}

fn contract(message: &str) -> AnalysisError {
    AnalysisError::Source(SourceError::Invalid(message.to_owned()))
}

pub(super) fn augments(
    offer: &WorkOffer,
    work: &Work,
    context: &Context,
    rows: &RowMaker<'_>,
    backend: &dyn Backend,
    reader: &dyn TitleReader,
    current: Current<'_>,
) -> Result<Offered, AnalysisError> {
    let snapshot = rows.mapping.snapshot_id.as_str();
    let resolver = Resolver { work, backend, reader, mapping: rows.mapping, current };
    let settled = Settled::of(resolver.each(&offer.cards))?;
    current.check()?;
    let ids = settled.ids();
    let distinct: HashSet<&String> = ids.iter().collect();
    let valid = ids.len() >= 2 && distinct.len() == ids.len() && !work.chosen.iter().any(|c| distinct.contains(c));
    let partial = ids.len() < settled.cards.len();
    let status = match (valid, partial) {
        (false, _) => OfferStatus::CheckTitles,
        (true, false) => OfferStatus::Ready,
        (true, true) => OfferStatus::SomeUnreadable,
    };
    let mut offered = settled.offered(partial, status);
    if !valid || work.chosen.len() >= MAX_AUGMENTS {
        return Ok(offered);
    }
    let slot_index = u32::try_from(work.chosen.len() + 1).unwrap_or(u32::MAX);
    let request = AugmentsRequest { context, slot_index, offered_augments: &ids, top_item_pivots_k: 1 };
    let raw = backend.augments(&request)?;
    let names = rows.names();
    let raw_power: HashMap<String, (f64, Vec<WhyLine>)> = raw
        .recommendations
        .iter()
        .filter_map(|r| {
            r.score.power_score.map(|p| (r.canonical_id.clone(), (p, power_lines(&r.score, rows.locale, &names))))
        })
        .collect();
    let ranked = raw.on_ranked_scale();
    current.check()?;
    same_snapshot(snapshot, &ranked.snapshot_id)?;
    let returned: HashSet<&String> = ranked.recommendations.iter().map(|r| &r.canonical_id).collect();
    if !ranked.unresolved_inputs.is_empty() || ranked.recommendations.len() != ids.len() || returned != distinct {
        return Err(contract("the augment ranking does not cover the offered cards"));
    }
    let close = close_call(&ranked.recommendations);
    let positions = positions(&offered.titles);
    offered.badges = ranked
        .recommendations
        .iter()
        .enumerate()
        .map(|(index, rec)| {
            let top_percent = top_percent(rec.champion_rank, rec.champion_rank_total);
            let sampled = rec.score.effective_sample_size > 0.0;
            let (raw_p, p_lines) = raw_power
                .get(&rec.canonical_id)
                .map(|(p, lines)| (Some(*p), lines.clone()))
                .unwrap_or((None, Vec::new()));
            let effective_wr_delta = if pp_rounds_to_zero(rec.score.mechanistic_delta_logit) {
                rec.score.standardized_wr_delta
            } else {
                1.0 / (1.0 + (-rec.score.composite_score).exp()) - 0.5
            };
            Badge {
                evidence: super::evidence::evidence(
                    rec,
                    if offered.partial { None } else { ranked.recommendations.get(index + 1) },
                    rows,
                    &context.current_items,
                    raw_p,
                    p_lines,
                ),
                position: positions[rec.canonical_id.as_str()],
                rank: index + 1,
                name: rec.display_name.clone(),
                icon: rows.mapping.augment_icons.get(&rec.canonical_id).cloned(),
                power_ranked: rec.score.power_score.is_some(),
                reason: match (rec.score.power_score, top_percent) {
                    (Some(power), _) => {
                        rows.locale.tf("flow.power", &[("value", &percent(rows.locale, power, Sign::Always))])
                    }
                    (None, Some(pct)) => rows.locale.tf("flow.top_percent", &[("pct", &pct.to_string())]),
                    (None, None) => rows.locale.t("flow.few_games").to_owned(),
                },
                // The close call weighs the win-rate statistics, not the power scale.
                close_call: index == 0 && close && rec.score.power_score.is_none(),
                top_percent,
                why: augment_reasons(rec, rows.locale, &names),
                stats: if sampled {
                    rows.locale.stats_line(effective_wr_delta, rec.score.effective_sample_size)
                } else {
                    String::new()
                },
                wr_delta: sampled.then_some(effective_wr_delta),
                trap: rec.score.is_popular_trap,
            }
        })
        .collect();
    Ok(offered)
}

/// A retry may also mend what broke.
fn worst(seen: Option<BackendFailure>, failure: BackendFailure) -> Option<BackendFailure> {
    Some(if seen == Some(BackendFailure::Retry) { BackendFailure::Retry } else { failure })
}

/// Each resolved id's card. The caller checked that the ranking returned exactly these ids.
fn positions(titles: &[CardTitle]) -> HashMap<&str, usize> {
    titles.iter().enumerate().filter_map(|(index, title)| title.as_ref().map(|(id, _)| (id.as_str(), index))).collect()
}

/// N of "Top N%": the augment's place among all of the champion's augments.
fn top_percent(rank: Option<u32>, total: Option<u32>) -> Option<u32> {
    let (rank, total) = (rank?, total.filter(|t| *t > 0)?);
    Some((100 * u64::from(rank)).div_ceil(u64::from(total)).clamp(1, u64::from(u32::MAX)) as u32)
}

/// The top two are not separated: overlapping sensitivity or too little Bayesian separation
/// with real statistics; the same curated tier on tier-only snapshots.
fn close_call(ordered: &[AugmentRecommendation]) -> bool {
    let [first, second, ..] = ordered else {
        return false;
    };
    let separated = first.score.is_envelope_separated;
    if first.score.effective_sample_size > 0.0 && second.score.effective_sample_size > 0.0 {
        if separated == Some(true) {
            return false;
        }
        let confident = first.score.win_probability_over_next.is_some_and(|p| p >= 0.90);
        if first.score.is_bias_robust_on_means == Some(true) && confident {
            return false;
        }
        return separated == Some(false);
    }
    if first.curated_tier.is_some() || second.curated_tier.is_some() {
        return first.curated_tier == second.curated_tier;
    }
    separated == Some(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn top_percent_rounds_up_and_never_says_top_zero() {
        assert_eq!(top_percent(Some(1), Some(200)), Some(1));
        assert_eq!(top_percent(Some(3), Some(20)), Some(15));
        assert_eq!(top_percent(Some(7), Some(20)), Some(35));
        assert_eq!(top_percent(Some(1), Some(0)), None, "no total");
        assert_eq!(top_percent(None, Some(10)), None);
    }

    #[test]
    fn a_close_call_is_two_cards_the_data_cannot_separate() {
        let path = format!("{}/tests/fixtures/api/augments.json", env!("CARGO_MANIFEST_DIR"));
        let recorded: crate::api::AugmentsResponse =
            serde_json::from_str(&std::fs::read_to_string(path).expect("recorded fixture")).expect("the contract");
        let pair = |n_eff: f64, separated: bool, robust: bool, confidence: f64, tiers: [Option<i32>; 2]| {
            let mut pair: Vec<AugmentRecommendation> = recorded.recommendations[..2].to_vec();
            for (rec, tier) in pair.iter_mut().zip(tiers) {
                rec.score.effective_sample_size = n_eff;
                rec.score.is_envelope_separated = Some(separated);
                rec.score.is_bias_robust_on_means = Some(robust);
                rec.score.win_probability_over_next = Some(confidence);
                rec.curated_tier = tier;
            }
            pair
        };
        let same = [Some(0), Some(0)];
        assert!(!close_call(&pair(40.0, true, false, 0.6, same)), "separated envelopes");
        assert!(close_call(&pair(40.0, false, false, 0.6, same)));
        assert!(!close_call(&pair(40.0, false, true, 0.95, same)), "robust and confident");
        assert!(close_call(&pair(40.0, false, true, 0.8, same)), "robust but not confident");
        assert!(close_call(&pair(0.0, true, true, 0.95, same)), "tier only: the same tier");
        assert!(!close_call(&pair(0.0, false, false, 0.5, [Some(0), Some(1)])), "tier only: another tier");
        assert!(!close_call(&recorded.recommendations[..1]), "one card");
    }
}
