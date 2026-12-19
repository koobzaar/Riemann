//! Arena analysis never submits a Mayhem pool or drops the lobby to fit a five-player limit.
use riemann_vision::{FrameColor, ocr_input, small_text};
use std::sync::Arc;

use super::{Analysis, AnalysisError, Analyzer, Current, Work, WorkCard, same_snapshot};
use crate::{
    api::LiveMapping,
    arena::{Card, Phase, Request, ResultData},
    game::MatchError,
};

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
            if request.offer.is_none() {
                let mut cards = Vec::with_capacity(offer.cards.len());
                for (index, card) in offer.cards.iter().enumerate() {
                    current.check()?;
                    let title = match card {
                        WorkCard::Corrected(text) | WorkCard::Refused(text) | WorkCard::Known(_, text) => text.clone(),
                        WorkCard::Unread(image) => self.reader.read(&ocr_input(image))?,
                    };
                    let mut reading = Card { title, ..Card::default() };
                    if let Some(details) = input.details.get(index)
                        && !matches!(card, WorkCard::Corrected(_))
                    {
                        current.check()?;
                        reading.description = self.reader.read(&small_text(&details.description, 125, 2))?;
                        reading.rarity = details.color.map(|c| match c {
                            FrameColor::Silver => "silver",
                            FrameColor::Gold => "gold",
                            FrameColor::Prismatic => "prismatic",
                        });
                    }
                    cards.push(reading);
                }
                request.offer = Some(cards);
            }
        } else {
            request.offer = None;
        }
        current.check()?;
        let decision = self.backend.arena(&request)?;
        current.check()?;
        same_snapshot(&mapping.snapshot_id, &decision.snapshot_id)?;
        Ok(Analysis {
            revision: work.revision,
            catalog: Arc::clone(mapping),
            locale: work.locale,
            arena: Some(Box::new(ResultData { request, decision, knowledge })),
            offered: None,
            items: None,
        })
    }
}
