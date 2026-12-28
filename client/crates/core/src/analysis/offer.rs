//! The cards on screen, once each is known for what it is (see `cards`): ranked by
//! `/v1/recommend/augments`.

use std::collections::{HashMap, HashSet};

use super::{
    AnalysisError, Current, Work, WorkOffer,
    cards::{CardTitle, Resolver, Settled},
    rows::{ItemRow, RowMaker},
    same_snapshot,
    scored::Scored,
};
use crate::{
    api::{AugmentRecommendation, AugmentsRequest, Context, gain_of},
    source::{Backend, SourceError, TitleReader},
    why::{Points, augment_notes},
};

/// The most augments a match of Mayhem gives: four by level, and one more from what the mode
/// adds for a season (a level past the last, a card of an event).
pub const MAX_CHOSEN: usize = 5;
/// The backend has the statistics of an augment by when it was taken, up to the fourth.
const LAST_SLOT: usize = 4;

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
    /// Stat shards, which nothing ranks.
    NoAugments,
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
    /// Cards that are a stat shard, by index, and the name read on each: no augment to rank.
    pub shards: Vec<(usize, String)>,
}

impl Settled {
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
        let left = |index: usize, title: &CardTitle| title.is_none() && !self.shard(index);
        let cards = self.cards.iter().enumerate();
        let read = cards.map(|(index, (text, title))| text.clone().filter(|_| left(index, title))).collect();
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
            shards: self.shards,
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
    let settled = Settled::of(resolver.each(&offer.cards), &work.chosen, rows.mapping)?;
    current.check()?;
    let ids = settled.ids();
    let doubts = settled.doubts(&work.chosen);
    let valid = ids.len() >= 2 && doubts.is_empty();
    let partial = settled.unread() > 0;
    let status = match (valid, partial) {
        (false, false) if ids.is_empty() && !settled.shards.is_empty() => OfferStatus::NoAugments,
        (false, _) => OfferStatus::CheckTitles,
        (true, false) => OfferStatus::Ready,
        (true, true) => OfferStatus::SomeUnreadable,
    };
    let mut offered = settled.offered(partial, status, doubts);
    if !valid || work.chosen.len() >= MAX_CHOSEN {
        return Ok(offered);
    }
    let slot_index = u32::try_from((work.chosen.len() + 1).min(LAST_SLOT)).unwrap_or(u32::MAX);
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

/// Each resolved id's card. The caller checked that the ranking returned exactly these ids.
fn positions(titles: &[CardTitle]) -> HashMap<&str, usize> {
    titles.iter().enumerate().filter_map(|(index, title)| title.as_ref().map(|(id, _)| (id.as_str(), index))).collect()
}
