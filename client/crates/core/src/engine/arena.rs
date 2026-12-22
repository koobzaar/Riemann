//! What only an Arena match has: picks with levels, and what an analysis says of its state.
use super::{Engine, Status, pick::Meaning};
use crate::{
    analysis::OfferStatus,
    api::LiveMapping,
    arena::{Kind, MAX_AUGMENTS, ResultData},
};
use riemann_vision::Card;
use std::collections::BTreeMap;

impl Engine {
    /// What was picked is held from now on.
    pub(super) fn arena_picked(&mut self, meaning: Meaning) {
        let Some(req) = self.session.game.as_mut().and_then(|g| g.arena.as_deref_mut()) else {
            return;
        };
        let arena = &mut self.session.arena;
        let learned = match meaning {
            Meaning::Ranked(choice) => arena.picked(req, *choice),
            Meaning::Titled(id) => {
                // `Multitool` is an item and an augment: without a ranking it cannot be told.
                let augment = |c: &&LiveMapping| c.augment_names.contains_key(&id) && !c.item_names.contains_key(&id);
                let Some(catalog) = self.catalog.as_deref().filter(augment) else {
                    return;
                };
                let most = catalog.augment_levels.get(&id).copied().unwrap_or(1);
                arena.picked_unranked(req, id, most)
            }
        };
        if learned {
            self.session.closed = None;
            self.session.picks.chosen = req.augments.keys().cloned().collect();
            self.invalidate(false);
        }
    }

    /// Learns from an analysis: the state of the match, and what each card says.
    pub(super) fn arena_result(&mut self, result: &ResultData, now: f64) {
        let Some(game) = &mut self.session.game else { return };
        let Some(req) = &mut game.arena else { return };
        let paid = self.session.arena.learn(result, req, game.clock);
        self.session.picks.chosen = req.augments.keys().cloned().collect();
        self.status = Status::Recommendations;
        let screen = &mut self.session.screen;
        screen.unreadable.clear();
        let decision = &result.decision;
        if let (Some(offer), Some(cards)) = (&screen.offer, &result.request.offer) {
            let known = |card: &Card| screen.readings.contains_key(&card.fingerprint());
            // The evaluator judges the cards together: one misread leaves none with a meaning.
            // Those it understood before are not to blame, unless there is nothing else.
            let one_spoiled_all = decision.kind == Some(Kind::Unreadable) && !offer.cards.iter().all(known);
            for (index, (card, reading)) in offer.cards.iter().zip(cards).enumerate() {
                let card = card.fingerprint();
                if decision.unread(index) {
                    if one_spoiled_all && screen.readings.contains_key(&card) {
                        continue;
                    }
                    screen.readings.remove(&card);
                    screen.titles.remove(&card);
                    screen.read.insert(card, reading.title.clone());
                    screen.unreadable.push(card);
                    continue;
                }
                screen.readings.insert(card, reading.clone());
                if let Some(pick) = decision.ranked.iter().find(|p| p.index == Some(index)) {
                    screen.titles.insert(card, (pick.id.clone(), pick.name.clone()));
                    screen.read.remove(&card);
                } else {
                    screen.read.insert(card, reading.title.clone());
                }
            }
        }
        if !screen.unreadable.is_empty() {
            self.status = Status::Offer(OfferStatus::SomeUnreadable);
            self.retry_unreadable(now);
        }
        self.refresh_display(false);
        if paid {
            self.invalidate(false);
        }
    }

    pub(super) fn arena_chosen(&mut self, texts: &[String]) {
        let Some(catalog) = &self.catalog else {
            return;
        };
        let mut levels = BTreeMap::new();
        for text in texts.iter().map(|s| s.trim()).filter(|s| !s.is_empty()) {
            let (name, level) = text
                .rsplit_once(" +")
                .and_then(|(name, n)| n.parse::<u8>().ok().map(|v| (name, v)))
                .unwrap_or((text, 1));
            let Ok(id) = catalog.augment_named(name) else {
                self.status = Status::NoAugment(text.into());
                return;
            };
            if !(1..=catalog.augment_levels.get(&id).copied().unwrap_or(1)).contains(&level) {
                self.status = Status::NoAugment(text.into());
                return;
            }
            levels.insert(id, level);
        }
        if levels.len() > MAX_AUGMENTS || (levels.contains_key("adapt") && levels.contains_key("escapade")) {
            return;
        }
        if let Some(req) = self.session.game.as_mut().and_then(|g| g.arena.as_deref_mut()) {
            self.session.picks.chosen = levels.keys().cloned().collect();
            req.augments = levels;
            self.invalidate(true);
        }
    }
}
