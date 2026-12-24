//! Arena analysis never submits a Mayhem pool or drops the lobby to fit a five-player limit.
use riemann_vision::{FrameColor, ocr_input, small_text};
use std::sync::{Arc, Mutex, PoisonError};

use super::{Analysis, AnalysisError, Analyzer, Current, Work, WorkCard, WorkOffer, same_snapshot};
use crate::{
    api::LiveMapping,
    arena::{Card, Decision, Input, Phase, Request, ResultData, without_heading},
    game::MatchError,
    source::{Backend, SourceError},
};

/// The last decision and what it answers. The standings are read again every second and seldom
/// say anything new: a decision depends on its request alone, so the same one is not sent twice.
#[derive(Debug, Default)]
pub struct LastDecision {
    last: Mutex<Option<(Arc<LiveMapping>, Request, Decision)>>,
}

impl LastDecision {
    fn on(
        &self,
        request: &Request,
        catalog: &Arc<LiveMapping>,
        backend: &dyn Backend,
    ) -> Result<Decision, SourceError> {
        let lock = || self.last.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((in_use, asked, decision)) = lock().as_ref()
            && Arc::ptr_eq(in_use, catalog)
            && asked == request
        {
            return Ok(decision.clone());
        }
        let decision = backend.arena(request)?;
        *lock() = Some((Arc::clone(catalog), request.clone(), decision.clone()));
        Ok(decision)
    }
}

impl Analyzer {
    pub(super) fn arena(
        &self,
        work: &Work,
        state: &Request,
        mapping: &Arc<LiveMapping>,
        current: Current<'_>,
    ) -> Result<Analysis, AnalysisError> {
        let input = work.arena.as_ref().ok_or(MatchError::Invalid)?;
        let mut request = state.clone();
        request.locale = work.locale.backend();
        let mut knowledge = input.knowledge.clone();
        if let Some(hud) = &input.hud {
            knowledge.read(hud, &mut request, self.reader.as_ref());
            current.check()?;
        }
        if let Some(board) = &input.board {
            knowledge.read_board(board, &mut request, self.reader.as_ref(), mapping);
            current.check()?;
        }
        if let Some(offer) = &work.offer {
            request.phase = Phase::Preparation;
            request.offer = Some(self.arena_cards(offer, input, work.reading.backend(), mapping, current)?);
        }
        current.check()?;
        let decide = |request: &Request| self.last_decision.on(request, mapping, self.backend.as_ref());
        let mut decision = decide(&request)?;
        if let (Some(offer), Some(cards)) = (&work.offer, &mut request.offer)
            && read_as_before(offer, &decision, cards)
        {
            current.check()?;
            decision = decide(&request)?;
        }
        current.check()?;
        same_snapshot(&mapping.snapshot_id, &decision.snapshot_id)?;
        Ok(Analysis {
            revision: work.revision,
            catalog: Arc::clone(mapping),
            locale: work.locale,
            arena: Some(Box::new(ResultData { request, decision, knowledge })),
            offered: None,
            items: None,
            chosen: Vec::new(),
        })
    }

    fn arena_cards(
        &self,
        offer: &WorkOffer,
        input: &Input,
        reading: &str,
        mapping: &LiveMapping,
        current: Current<'_>,
    ) -> Result<Vec<Card>, AnalysisError> {
        let read = |(index, card): (usize, &WorkCard)| {
            current.check()?;
            let title = match card {
                WorkCard::Read(card) => return Ok(card.clone()),
                // Picked from the list of all augments: the evaluator knows their names only.
                WorkCard::Corrected(id) if mapping.augment_names.contains_key(id) => {
                    return Ok(Card { title: mapping.augment_name(id, reading), ..Card::default() });
                }
                WorkCard::Corrected(text) | WorkCard::Refused(text) | WorkCard::Known(_, text) => {
                    return Ok(Card { title: text.clone(), ..Card::default() });
                }
                WorkCard::Unread(image) | WorkCard::Changed(image, _) => self.reader.read(&ocr_input(image))?,
            };
            let title = without_heading(&title, reading, mapping).to_owned();
            let Some(details) = input.details.get(index) else { return Ok(Card { title, ..Card::default() }) };
            current.check()?;
            Ok(Card {
                title,
                description: self.reader.read(&small_text(&details.description, 125, 2))?,
                rarity: details.color.map(|color| match color {
                    FrameColor::Silver => "silver",
                    FrameColor::Gold => "gold",
                    FrameColor::Prismatic => "prismatic",
                }),
            })
        };
        offer.cards.iter().enumerate().map(read).collect()
    }
}

/// Gives a card read again to no avail what was read on it before; whether there was one. The
/// evaluator judges the three together, so it is asked once more.
fn read_as_before(offer: &WorkOffer, decision: &Decision, cards: &mut [Card]) -> bool {
    let mut any = false;
    for (index, (card, reading)) in offer.cards.iter().zip(cards).enumerate() {
        if let WorkCard::Changed(_, before) = card
            && let WorkCard::Read(before) = &**before
            && decision.unread(index)
        {
            reading.clone_from(before);
            any = true;
        }
    }
    any
}
