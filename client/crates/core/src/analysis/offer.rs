//! The cards on screen: their titles (known, corrected or read) resolved to catalog entries,
//! then ranked by `/v1/recommend/augments`.

use std::collections::{HashMap, HashSet};

use super::{
    AnalysisError, Current, Work, WorkCard, WorkOffer,
    rows::{ItemRow, RowMaker},
    same_snapshot,
    scored::Scored,
};
use crate::{
    api::{AugmentRecommendation, AugmentsRequest, Context, LiveMapping, ResolveRequest, gain_of},
    source::{Backend, SourceError, TitleReader},
    why::{Points, augment_notes},
};

/// What a card resolved to: `(canonical id, display name)`; `None` when unreadable.
pub type CardTitle = Option<(String, String)>;

/// The overlay's longest title is far below this; a longer read is noise.
const MAX_TITLE_CHARS: usize = 160;
/// Augments a match takes.
const MAX_AUGMENTS: usize = 4;

/// Items asked for beside each card: the shop as it would rank with that augment. The backend ranks
/// all of it whatever the number.
const ITEMS_AFTER: u32 = 5;

/// An offered card, ranked.
#[derive(Debug, Clone, PartialEq)]
pub struct Badge {
    pub id: String,
    /// Card index, left to right.
    pub position: usize,
    pub rank: usize,
    pub name: String,
    pub scored: Option<Scored>,
    /// Its place among all the augments of the champion, and how many there are.
    pub place: Option<(u32, u32)>,
    pub close_call: bool,
    pub trap: bool,
    /// The shop with this augment, best first. Empty with a full inventory.
    pub shop: Vec<Pivot>,
    pub trio: Option<Trio>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Pivot {
    pub row: ItemRow,
    pub gain: Option<Points>,
    /// The augment works only with this item.
    pub asked: bool,
}

/// Three augments that win more together, this one among them.
#[derive(Debug, Clone, PartialEq)]
pub struct Trio {
    pub partners: Vec<String>,
    pub missing: Vec<String>,
    pub completed: bool,
    pub gain: Option<Points>,
    /// The share of those games it won.
    pub rate: f64,
    pub games: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OfferStatus {
    Ready,
    SomeUnreadable,
    CheckTitles,
}

/// Why a title that was read cannot be right.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Doubt {
    /// Another card reads the same.
    Twice,
    /// The player already holds that augment.
    Held,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Offered {
    pub titles: Vec<CardTitle>,
    pub badges: Vec<Badge>,
    /// A card is unreadable, and it could be the best.
    pub partial: bool,
    pub status: OfferStatus,
    /// Cards with a title that cannot be right, by index: the offer has no ranking.
    pub doubts: Vec<(usize, Doubt)>,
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

    /// No offer has an augment twice, nor one the player holds.
    fn doubts(&self, chosen: &[String]) -> Vec<(usize, Doubt)> {
        let ids = self.ids();
        let doubt = |id: &String| {
            if chosen.contains(id) {
                return Some(Doubt::Held);
            }
            (ids.iter().filter(|other| *other == id).count() > 1).then_some(Doubt::Twice)
        };
        let titles = self.cards.iter().map(|(_, title)| title.as_ref()).enumerate();
        titles.filter_map(|(index, title)| Some((index, doubt(&title?.0)?))).collect()
    }

    fn offered(self, partial: bool, status: OfferStatus, doubts: Vec<(usize, Doubt)>) -> Offered {
        let read = self.cards.iter().map(|(text, title)| text.clone().filter(|_| title.is_none())).collect();
        let titles = self.cards.into_iter().map(|(_, title)| title).collect();
        Offered {
            titles,
            badges: Vec::new(),
            partial,
            status,
            doubts,
            backend: self.failure,
            failed: self.failed,
            read,
        }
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
        let (text, typed, color) = match card {
            WorkCard::Known(id, name) => {
                return Resolved { text: None, outcome: Ok(Outcome::Title(Some((id.clone(), name.clone())))) };
            }
            WorkCard::Refused(text) => {
                return Resolved { text: Some(text.clone()), outcome: Ok(Outcome::Failed(BackendFailure::Broken)) };
            }
            WorkCard::Changed(face, before) => {
                let read = self.resolve(&WorkCard::Unread(face.clone()));
                return match read.outcome {
                    Ok(Outcome::Title(Some(_))) | Err(_) => read,
                    Ok(Outcome::Title(None) | Outcome::Failed(_)) => self.resolve(before),
                };
            }
            WorkCard::Corrected(text) => (text.clone(), true, None),
            WorkCard::Read(card) => (card.title.clone(), false, None),
            // An unreadable card is read again from a later frame; the controls window says
            // why the reader fails.
            WorkCard::Unread(face) => match self.reader.read(&riemann_vision::ocr_input(&face.title)) {
                Ok(text) => (text, false, face.color),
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
        let outcome = match self.lookup(&text, typed, color) {
            Ok(title) => Ok(Outcome::Title(title)),
            Err(AnalysisError::Source(error)) => Ok(Outcome::Failed(BackendFailure::of(&error))),
            Err(error) => Err(error),
        };
        Resolved { text: Some(text), outcome }
    }

    fn lookup(
        self,
        text: &str,
        typed: bool,
        color: Option<riemann_vision::FrameColor>,
    ) -> Result<CardTitle, AnalysisError> {
        let text = text.to_owned();
        // The screen shows the game's language; the player may type in their own.
        let reading = self.work.reading.backend();
        let player = self.work.locale.backend();
        // Picked from the list of all of them.
        if typed && self.mapping.augment_names.contains_key(&text) {
            let name = self.mapping.augment_name(&text, player);
            return Ok(Some((text, name)));
        }
        let languages: &[&str] = if typed && player != reading { &[reading, player] } else { &[reading] };
        if let Some(exact) = languages.iter().find_map(|locale| self.mapping.augment_titled(locale, &text, color)) {
            return Ok(Some(exact));
        }
        self.current.check()?;
        // The backend matches an augment in every language at once.
        self.ask(if typed { "auto" } else { self.mapping.language(self.work.reading) }, &text)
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
    let doubts = settled.doubts(&work.chosen);
    let valid = ids.len() >= 2 && doubts.is_empty();
    let partial = ids.len() < settled.cards.len();
    let status = match (valid, partial) {
        (false, _) => OfferStatus::CheckTitles,
        (true, false) => OfferStatus::Ready,
        (true, true) => OfferStatus::SomeUnreadable,
    };
    let mut offered = settled.offered(partial, status, doubts);
    if !valid || work.chosen.len() >= MAX_AUGMENTS {
        return Ok(offered);
    }
    let slot_index = u32::try_from(work.chosen.len() + 1).unwrap_or(u32::MAX);
    let request = AugmentsRequest { context, slot_index, offered_augments: &ids, top_item_pivots_k: ITEMS_AFTER };
    let ranked = backend.augments(&request)?;
    current.check()?;
    same_snapshot(snapshot, &ranked.snapshot_id)?;
    let returned: HashSet<&String> = ranked.recommendations.iter().map(|r| &r.canonical_id).collect();
    let asked: HashSet<&String> = ids.iter().collect();
    if !ranked.unresolved_inputs.is_empty() || ranked.recommendations.len() != ids.len() || returned != asked {
        return Err(contract("the augment ranking does not cover the offered cards"));
    }
    let positions = positions(&offered.titles);
    offered.badges = ranked
        .recommendations
        .iter()
        .enumerate()
        .map(|(index, rec)| badge(index, &ranked.recommendations, positions[rec.canonical_id.as_str()], partial, rows))
        .collect();
    Ok(offered)
}

fn badge(index: usize, ranked: &[AugmentRecommendation], position: usize, partial: bool, rows: &RowMaker<'_>) -> Badge {
    let rec = &ranked[index];
    // With a card unread, the next in the order may not be the next best.
    let next = ranked.get(index + 1).filter(|_| !partial).map(|next| (next.display_name.clone(), &next.score));
    Badge {
        id: rec.canonical_id.clone(),
        position,
        rank: index + 1,
        name: rec.display_name.clone(),
        scored: Scored::of(&rec.score, next, augment_notes(rec, &rows.names()), rows.locale),
        place: rec.champion_rank.zip(rec.champion_rank_total).filter(|(rank, total)| *rank > 0 && rank <= total),
        close_call: index == 0 && ranked.get(1).is_some_and(|next| rec.score.ties_with(&next.score)),
        trap: rec.score.is_popular_trap,
        shop: rec
            .top_item_pivots
            .iter()
            .map(|pivot| Pivot {
                row: rows.item(&pivot.item_id),
                gain: pivot.composite_score.and_then(|score| Points::of(gain_of(score))),
                asked: pivot.reason_codes.iter().any(|code| code == "required_by_augment"),
            })
            .collect(),
        trio: rec.trio_matches.first().map(|trio| Trio {
            partners: trio.partner_augment_ids.clone(),
            missing: trio.missing_augment_ids.clone(),
            completed: trio.completed,
            gain: trio.shrunk_excess_logit.and_then(|logit| Points::of(gain_of(logit))),
            rate: trio.win_rate,
            games: trio.games,
        }),
    }
}

/// A retry may also mend what broke.
fn worst(seen: Option<BackendFailure>, failure: BackendFailure) -> Option<BackendFailure> {
    Some(if seen == Some(BackendFailure::Retry) { BackendFailure::Retry } else { failure })
}

/// Each resolved id's card. The caller checked that the ranking returned exactly these ids.
fn positions(titles: &[CardTitle]) -> HashMap<&str, usize> {
    titles.iter().enumerate().filter_map(|(index, title)| title.as_ref().map(|(id, _)| (id.as_str(), index))).collect()
}
