//! Arena picks are observed only in a focused modal and committed when it closes.
use super::{Engine, INCOMPLETE_GRACE_S, Status, UNREADABLE_RETRY_S};
use crate::{
    analysis::OfferStatus,
    arena::{Kind, MAX_AUGMENTS, Press, ResultData},
    view::{DesignPoint, DesignRect},
};
use std::collections::BTreeMap;

impl Engine {
    pub(super) fn arena_press(&mut self, point: DesignPoint, now: f64) {
        if !self.focused() || self.session.screen.board {
            return;
        }
        let screen = &self.session.screen;
        let (Some(offer), Some(client)) = (&screen.offer, screen.client) else {
            return;
        };
        let Some(index) = offer.cards.iter().position(|c| DesignRect::of(c.bounds, client).contains(point)) else {
            return;
        };
        let card = offer.cards[index].fingerprint();
        let choice = self
            .session
            .shown
            .as_ref()
            .and_then(|a| a.arena.as_ref())
            .and_then(|a| a.decision.ranked.iter().find(|choice| choice.index == Some(index)))
            .cloned();
        self.session.arena.pressed(Press { index, card, choice, named: None, at: now });
    }

    /// The panel closed after a press: what was picked is held from now on.
    pub(super) fn arena_picked(&mut self) {
        let Some(req) = self.session.game.as_mut().and_then(|g| g.arena.as_deref_mut()) else {
            return;
        };
        let catalog = self.catalog.as_deref();
        // `Multitool` is an item and an augment: without a ranking it cannot be told.
        let levels = |id: &str| {
            let catalog = catalog.filter(|c| c.augment_names.contains_key(id) && !c.item_names.contains_key(id))?;
            Some(catalog.augment_levels.get(id).copied().unwrap_or(1))
        };
        if self.session.arena.picked(req, levels) {
            self.session.chosen = req.augments.keys().cloned().collect();
            self.invalidate(false);
        }
    }

    /// Some offered cards changed: the badges of the others stay, without a place until the
    /// new ones are read.
    pub(super) fn keep_badges(&mut self, kept: &[bool]) {
        let shown = self.session.shown.as_mut().and_then(|a| a.arena.as_mut());
        let holds = shown.is_some_and(|result| {
            let decision = &mut result.decision;
            decision.ranked.retain(|c| c.index.is_some_and(|i| kept.get(i) == Some(&true)));
            decision.unreadable = (0..kept.len()).filter(|i| !kept[*i]).collect();
            decision.reroll = false;
            decision.reroll_bar = None;
            !decision.ranked.is_empty()
        });
        if !holds {
            self.session.shown = None;
        }
        self.shown_changes += 1;
    }

    /// Learns from an analysis; whether it replaces what is shown.
    pub(super) fn arena_result(&mut self, result: &ResultData, now: f64) -> bool {
        let Some(game) = &mut self.session.game else {
            return false;
        };
        let Some(req) = &mut game.arena else {
            return false;
        };
        let paid = self.session.arena.learn(result, req, game.clock);
        self.session.chosen = req.augments.keys().cloned().collect();
        self.status = Status::Recommendations;
        let screen = &mut self.session.screen;
        screen.unreadable.clear();
        let decision = &result.decision;
        let failed = |index: usize| decision.kind == Some(Kind::Unreadable) || decision.unreadable.contains(&index);
        if let (Some(offer), Some(cards)) = (&screen.offer, &req.offer) {
            for (index, (card, reading)) in offer.cards.iter().zip(cards).enumerate() {
                let fp = card.fingerprint();
                screen.read.insert(fp, reading.title.clone());
                if failed(index) {
                    screen.titles.remove(&fp);
                    screen.unreadable.push(fp);
                } else if !screen.reread.contains(&fp)
                    && let Some(pick) = decision.ranked.iter().find(|p| p.index == Some(index))
                {
                    screen.titles.insert(fp, (pick.id.clone(), pick.name.clone()));
                }
            }
        }
        if !screen.unreadable.is_empty() {
            self.status = Status::Offer(OfferStatus::SomeUnreadable);
            self.session.retry_at = Some(now + UNREADABLE_RETRY_S);
            req.offer = None;
        } else if !screen.reread.is_empty() {
            req.offer = None;
        }
        // A glint over a card already ranked can spoil its reading: its badge stays a moment.
        let loses = self
            .session
            .shown
            .as_ref()
            .and_then(|a| a.arena.as_ref())
            .is_some_and(|a| a.decision.ranked.iter().any(|c| c.index.is_some_and(failed)));
        let keep = if loses {
            now - *screen.unreadable_since.get_or_insert(now) < INCOMPLETE_GRACE_S
        } else {
            screen.unreadable_since = None;
            false
        };
        self.refresh_display(false);
        if paid {
            self.invalidate(true);
        }
        !keep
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
            self.session.chosen = levels.keys().cloned().collect();
            req.augments = levels;
            self.invalidate(true);
        }
    }
}
