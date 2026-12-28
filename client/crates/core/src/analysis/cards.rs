//! What each card on offer is. The text of a card proposes: every augment it may name. What
//! else the card and the offer show disposes: the color of its frame, the augments the player
//! holds and the other cards. So two augments of one name, or of one first line, need no rule of
//! their own, in any language.

use riemann_vision::FrameColor;

use super::{AnalysisError, Current, Work, WorkCard, offer::BackendFailure, same_snapshot};
use crate::{
    api::{LiveMapping, ResolveRequest},
    source::{Backend, SourceError, TitleReader},
};

/// The overlay's longest title is far below this; a longer read is noise.
const MAX_TITLE_CHARS: usize = 160;

/// What a card resolved to: `(canonical id, display name)`; `None` when unreadable.
pub type CardTitle = Option<(String, String)>;

/// What the text of a card names.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Named {
    /// The augments it may be, by `(canonical id, display name)`: more than one when the text
    /// cannot tell them apart, none when it names nothing.
    Augments(Vec<(String, String)>),
    /// A stat shard of an anvil. The game shows it on a card like an augment's.
    Shard,
    /// The backend failed on it.
    Failed(BackendFailure),
}

/// One card: the text read or typed on it, the color of its frame, and what the text names.
pub(super) struct Reading {
    pub text: Option<String>,
    pub color: Option<FrameColor>,
    pub named: Result<Named, AnalysisError>,
}

impl Reading {
    fn of(named: Named) -> Self {
        Self { text: None, color: None, named: Ok(named) }
    }
}

/// Every card's outcome, each on its own: one card the backend failed on leaves the others'
/// titles, and its own text, for the player to correct.
pub(super) struct Settled {
    pub cards: Vec<(Option<String>, CardTitle)>,
    /// The cards that are a stat shard, by index, and the name read on each.
    pub shards: Vec<(usize, String)>,
    pub failure: Option<BackendFailure>,
    pub failed: Vec<(usize, BackendFailure)>,
}

impl Settled {
    /// A newer state or catalog is a new analysis, not a failed card.
    pub fn of(readings: Vec<Reading>, held: &[String], mapping: &LiveMapping) -> Result<Self, AnalysisError> {
        let mut settled = Self { cards: Vec::new(), shards: Vec::new(), failure: None, failed: Vec::new() };
        let mut texts = Vec::with_capacity(readings.len());
        let mut seen = Vec::with_capacity(readings.len());
        for (index, Reading { text, color, named }) in readings.into_iter().enumerate() {
            let augments = match named? {
                Named::Augments(augments) => augments,
                Named::Shard => {
                    settled.shards.push((index, text.clone().unwrap_or_default()));
                    Vec::new()
                }
                Named::Failed(failure) => {
                    settled.failure = worst(settled.failure, failure);
                    settled.failed.push((index, failure));
                    Vec::new()
                }
            };
            texts.push(text);
            seen.push(Seen { augments, color });
        }
        settled.cards = texts.into_iter().zip(told_apart(seen, held, mapping)).collect();
        Ok(settled)
    }

    pub fn ids(&self) -> Vec<String> {
        self.cards.iter().filter_map(|(_, title)| title.as_ref()).map(|(id, _)| id.clone()).collect()
    }

    pub fn shard(&self, index: usize) -> bool {
        self.shards.iter().any(|(shard, _)| *shard == index)
    }

    /// The cards left with nothing: no title, and no stat shard either.
    pub fn unread(&self) -> usize {
        let untitled = self.cards.iter().enumerate().filter(|(_, (_, title))| title.is_none());
        untitled.filter(|(index, _)| !self.shard(*index)).count()
    }
}

/// A retry may also mend what broke.
fn worst(seen: Option<BackendFailure>, failure: BackendFailure) -> Option<BackendFailure> {
    Some(if seen == Some(BackendFailure::Retry) { BackendFailure::Retry } else { failure })
}

/// What a card shows of the augment it is.
struct Seen {
    augments: Vec<(String, String)>,
    color: Option<FrameColor>,
}

/// The one augment each card can be, where what is seen leaves one. A card may be only an
/// augment of its frame's rarity, that the player does not hold, and that no other card is: the
/// game offers no augment twice. Evidence that would leave a card with nothing is not used on it:
/// a catalog without rarities, or a list of held augments that is wrong, costs no title.
fn told_apart(mut cards: Vec<Seen>, held: &[String], mapping: &LiveMapping) -> Vec<CardTitle> {
    for card in &mut cards {
        let color = card.color;
        narrow(&mut card.augments, |id| color.is_some() && mapping.augment_color(id) == color);
        narrow(&mut card.augments, |id| !held.iter().any(|held| held == id));
    }
    // Each card that became one augment may leave another with one: at most once a card.
    for _ in 0..cards.len() {
        let taken: Vec<(usize, String)> = (cards.iter().enumerate())
            .filter_map(|(index, card)| match &card.augments[..] {
                [(id, _)] => Some((index, id.clone())),
                _ => None,
            })
            .collect();
        let mut changed = false;
        for (index, card) in cards.iter_mut().enumerate().filter(|(_, card)| card.augments.len() > 1) {
            let before = card.augments.len();
            narrow(&mut card.augments, |id| !taken.iter().any(|(other, taken)| *other != index && taken == id));
            changed |= card.augments.len() != before;
        }
        if !changed {
            break;
        }
    }
    cards.into_iter().map(|card| <[_; 1]>::try_from(card.augments).ok().map(|[title]| title)).collect()
}

/// Keeps the augments that `may_be`, when that leaves any.
fn narrow(augments: &mut Vec<(String, String)>, may_be: impl Fn(&str) -> bool) {
    if augments.len() > 1 && augments.iter().any(|(id, _)| may_be(id)) {
        augments.retain(|(id, _)| may_be(id));
    }
}

/// Turns the cards' titles into catalog entries for one analysis.
#[derive(Clone, Copy)]
pub(super) struct Resolver<'a> {
    pub work: &'a Work,
    pub backend: &'a dyn Backend,
    pub reader: &'a dyn TitleReader,
    pub mapping: &'a LiveMapping,
    pub current: Current<'a>,
}

impl Resolver<'_> {
    /// Every card at once: each card still to read gets its own thread but the last, which
    /// runs on this one; known cards need none.
    pub fn each(self, cards: &[WorkCard]) -> Vec<Reading> {
        let settled = |card: &WorkCard| matches!(card, WorkCard::Known(..) | WorkCard::Shard(_));
        let last = cards.iter().rposition(|card| !settled(card));
        std::thread::scope(|scope| {
            let running: Vec<_> = cards
                .iter()
                .enumerate()
                .map(|(index, card)| match card {
                    WorkCard::Known(..) | WorkCard::Shard(_) => None,
                    _ if Some(index) == last => None,
                    _ => Some(super::spawn(scope, "card", move || self.read(card))),
                })
                .collect();
            let mut here = last.map(|index| self.read(&cards[index]));
            cards
                .iter()
                .zip(running)
                .map(|(card, job)| match job {
                    Some(Ok(job)) => super::join(job),
                    Some(Err(error)) => Reading { text: None, color: None, named: Err(error) },
                    None if settled(card) => self.read(card),
                    None => here.take().unwrap_or_else(|| unreachable!("one card runs here")),
                })
                .collect()
        })
    }

    fn read(self, card: &WorkCard) -> Reading {
        let nothing = || Reading::of(Named::Augments(Vec::new()));
        let (text, typed, color) = match card {
            WorkCard::Known(id, name) => return Reading::of(Named::Augments(vec![(id.clone(), name.clone())])),
            WorkCard::Shard(text) => return Reading { text: Some(text.clone()), ..Reading::of(Named::Shard) },
            WorkCard::Refused(text) => {
                return Reading { text: Some(text.clone()), ..Reading::of(Named::Failed(BackendFailure::Broken)) };
            }
            WorkCard::Changed(face, before) => {
                let read = self.read(&WorkCard::Unread(face.clone()));
                return match &read.named {
                    Ok(Named::Augments(augments)) if augments.is_empty() => self.read(before),
                    Ok(Named::Failed(_)) => self.read(before),
                    Ok(Named::Augments(_) | Named::Shard) | Err(_) => read,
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
                ) => return nothing(),
            },
        };
        let text: String = text.trim().chars().take(MAX_TITLE_CHARS).collect();
        if text.is_empty() {
            return nothing();
        }
        let named = match self.lookup(&text, typed) {
            Ok(named) => Ok(named),
            Err(AnalysisError::Source(error)) => Ok(Named::Failed(BackendFailure::of(&error))),
            Err(error) => Err(error),
        };
        Reading { text: Some(text), color, named }
    }

    fn lookup(self, text: &str, typed: bool) -> Result<Named, AnalysisError> {
        // The screen shows the game's language; the player may type in their own.
        let reading = self.work.reading.backend();
        let player = self.work.locale.backend();
        // Picked from the list of all of them.
        if typed && self.mapping.augment_names.contains_key(text) {
            return Ok(Named::Augments(vec![(text.to_owned(), self.mapping.augment_name(text, player))]));
        }
        let languages: &[&str] = if typed && player != reading { &[reading, player] } else { &[reading] };
        let exact = languages.iter().map(|locale| self.mapping.augments_titled(locale, text));
        if let Some(one) = exact.filter_map(|augments| <[_; 1]>::try_from(augments).ok()).next() {
            return Ok(Named::Augments(one.into()));
        }
        if languages.iter().any(|locale| self.mapping.shard_titled(locale, text)) {
            return Ok(Named::Shard);
        }
        self.current.check()?;
        // The backend matches a read with a typo or a lost accent, in every language at once for
        // a typed one. Of augments that share the name it knows which the mode offers.
        let locale = if typed { "auto" } else { self.mapping.language(self.work.reading) };
        let request = ResolveRequest { mode: self.work.game.mode, locale, text };
        let resolved = self.backend.resolve_augment(&request)?;
        let snapshot = resolved
            .snapshot_id
            .as_deref()
            .ok_or_else(|| AnalysisError::Source(SourceError::Invalid("a resolve names no snapshot".to_owned())))?;
        same_snapshot(&self.mapping.snapshot_id, snapshot)?;
        Ok(Named::Augments(resolved.into_matches()))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::{api::Rarity, testing::fixture};

    fn mapping() -> LiveMapping {
        let mut mapping: LiveMapping = fixture("live_mapping_aram_mayhem");
        let rarities =
            [("dual_wield", Rarity::Prismatic), ("double_strike", Rarity::Silver), ("goliath", Rarity::Gold)];
        mapping.augment_rarities = rarities.into_iter().map(|(id, rarity)| (id.to_owned(), rarity)).collect();
        mapping
    }

    fn card(ids: &[&str], color: Option<FrameColor>) -> Seen {
        Seen { augments: ids.iter().map(|id| ((*id).to_owned(), (*id).to_owned())).collect(), color }
    }

    fn told(cards: Vec<Seen>, held: &[&str]) -> Vec<Option<String>> {
        let held: Vec<String> = held.iter().map(|id| (*id).to_owned()).collect();
        told_apart(cards, &held, &mapping()).into_iter().map(|title| title.map(|(id, _)| id)).collect()
    }

    const BOTH: [&str; 2] = ["double_strike", "dual_wield"];

    #[test]
    fn the_frame_tells_two_augments_of_one_name_apart() {
        assert_eq!(told(vec![card(&BOTH, Some(FrameColor::Silver))], &[]), [Some("double_strike".into())]);
        assert_eq!(told(vec![card(&BOTH, Some(FrameColor::Prismatic))], &[]), [Some("dual_wield".into())]);
        assert_eq!(told(vec![card(&BOTH, None)], &[]), [None], "nothing tells them apart");
        assert_eq!(told(vec![card(&BOTH, Some(FrameColor::Gold))], &[]), [None], "a frame of neither");
    }

    #[test]
    fn a_card_is_not_what_the_player_holds_nor_what_another_card_is() {
        assert_eq!(told(vec![card(&BOTH, None)], &["dual_wield"]), [Some("double_strike".into())]);
        let other = card(&["dual_wield"], None);
        assert_eq!(
            told(vec![card(&BOTH, None), other], &[]),
            [Some("double_strike".into()), Some("dual_wield".into())]
        );
        // Each card settled settles the next.
        let chain = vec![card(&["a", "b", "c"], None), card(&["a", "b"], None), card(&["a"], None)];
        assert_eq!(told(chain, &[]), [Some("c".into()), Some("b".into()), Some("a".into())]);
        assert_eq!(told(vec![card(&BOTH, None), card(&BOTH, None)], &[]), [None, None], "either could be either");
    }

    #[test]
    fn evidence_against_every_augment_of_a_card_is_not_used_on_it() {
        assert_eq!(told(vec![card(&["goliath"], Some(FrameColor::Silver))], &[]), [Some("goliath".into())]);
        assert_eq!(told(vec![card(&["goliath"], None)], &["goliath"]), [Some("goliath".into())], "a doubt, later");
        assert_eq!(told(vec![card(&BOTH, None)], &BOTH), [None]);
        let same = vec![card(&["goliath"], None), card(&["goliath"], None)];
        assert_eq!(told(same, &[]), [Some("goliath".into()), Some("goliath".into())], "read twice: a doubt, later");
        let mut unranked = mapping();
        unranked.augment_rarities = HashMap::new();
        let titles = told_apart(vec![card(&BOTH, Some(FrameColor::Silver))], &[], &unranked);
        assert_eq!(titles, [None], "a backend that sends no rarity");
    }
}
