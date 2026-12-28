//! Captured frames: the client's size, the offered cards and their titles.

use std::sync::Arc;

use riemann_vision::{Blocked, Card, Offer, Panel, Size};

use super::{Capture, Engine, INCOMPLETE_GRACE_S, SAMPLE_MAX_AGE_S, Screen, Status, UNREADABLE_RETRY_S};
use crate::analysis::{Analysis, BackendFailure, Face, WorkCard};

impl Screen {
    /// What a catalog that is gone said of the cards: an id may have moved, and a text it
    /// refused may resolve now.
    pub(super) fn forget_titles(&mut self) {
        self.titles.clear();
        self.shards.clear();
        self.refused.clear();
    }

    /// What is known of any other card goes.
    pub(super) fn keep_only(&mut self, cards: &[u64]) {
        self.titles.retain(|card, _| cards.contains(card));
        self.shards.retain(|card, _| cards.contains(card));
        self.readings.retain(|card, _| cards.contains(card));
        self.corrections.retain(|card, _| cards.contains(card));
        self.read.retain(|card, _| cards.contains(card));
        self.refused.retain(|card, _| cards.contains(card));
        self.unreadable.retain(|card| cards.contains(card));
        self.reread.retain(|card| cards.contains(card));
    }

    pub(super) fn fingerprints(&self) -> Vec<u64> {
        self.offer.iter().flat_map(|offer| offer.cards.iter().map(Card::fingerprint)).collect()
    }

    /// What an analysis is to do with a card.
    pub(super) fn work(&self, card: &Card) -> WorkCard {
        let fingerprint = card.fingerprint();
        let known = if let Some(reading) = self.readings.get(&fingerprint) {
            WorkCard::Read(reading.clone())
        } else if let Some((id, name)) = self.titles.get(&fingerprint) {
            WorkCard::Known(id.clone(), name.clone())
        } else if let Some(name) = self.shards.get(&fingerprint) {
            WorkCard::Shard(name.clone())
        } else if let Some(text) = self.refused.get(&fingerprint) {
            return WorkCard::Refused(text.clone());
        } else if let Some(text) = self.corrections.get(&fingerprint) {
            return WorkCard::Corrected(text.clone());
        } else {
            return WorkCard::Unread(Face::of(card));
        };
        if self.reread.contains(&fingerprint) { WorkCard::Changed(Face::of(card), Box::new(known)) } else { known }
    }
}

impl Engine {
    pub(super) fn on_capture(&mut self, game: u64, capture: Capture, now: f64) {
        if game != self.matches || !self.focused() || self.session.game.is_none() {
            return;
        }
        let (client, panel) = match capture {
            Capture::Arena { client, panel, hud } => {
                self.session.arena.screen(hud);
                (client, panel)
            }
            Capture::Board { client, board } => return self.board_open(client, board, now),
            Capture::Seen { client, panel } => (client, panel),
            // The screen did not change that fast.
            Capture::Missed if self.session.screen.seen_at.is_some_and(|at| now - at < SAMPLE_MAX_AGE_S) => return,
            Capture::Missed | Capture::Unusable => return self.clear_screen(),
        };
        self.session.arena.board_closed();
        let screen = &mut self.session.screen;
        screen.board = false;
        screen.seen_at = Some(now);
        let complete = matches!(panel, Panel::Offer(_));
        let (followed, blocked) = match panel {
            Panel::Offer(offer) => (self.session.follow(offer.cards.into_iter().map(Some).collect()), None),
            Panel::Partial(cards) => match self.session.follow(cards) {
                Some(followed) => (Some(followed), None),
                None => (None, Some(Blocked::Incomplete)),
            },
            Panel::Blocked(blocked) => (None, Some(blocked)),
            Panel::None => (None, None),
        };
        let screen = &mut self.session.screen;
        if blocked == Some(Blocked::Incomplete) && screen.client == Some(client) && screen.offer.is_some() {
            let since = *screen.incomplete_since.get_or_insert(now);
            if now - since < INCOMPLETE_GRACE_S {
                return;
            }
        }
        screen.incomplete_since = None;
        let closed = followed.is_none() && blocked.is_none();
        self.session.follow_press(followed.as_ref().filter(|_| complete).map(|f| &f.offer), now);
        let screen = &mut self.session.screen;
        if blocked == Some(Blocked::UnsupportedLayout) {
            self.status = Status::Blocked(Blocked::UnsupportedLayout);
            screen.offer = None;
            screen.corrections.clear();
            screen.blocked = blocked;
            self.clear_screen();
            return self.refresh_display(true);
        }
        screen.blocked = blocked;
        let before = screen.fingerprints();
        let (offer, changed) = followed.map_or((None, Vec::new()), |f| (Some(f.offer), f.changed));
        let last = std::mem::replace(&mut screen.offer, offer);
        if screen.fingerprints() != before {
            self.cards_replaced(last, now);
        }
        self.read_again(changed, now);
        if closed {
            self.picked(now);
        }
        self.visible(client);
        self.refresh_display(true);
    }

    /// Other cards are on screen than `last`: an offer opened, closed or had cards rerolled.
    fn cards_replaced(&mut self, last: Option<Offer>, now: f64) {
        let session = &mut self.session;
        session.failures = 0;
        let cards = session.screen.fingerprints();
        match last {
            Some(last) if cards.is_empty() => session.close(last),
            Some(_) => session.screen.keep_only(&cards),
            None => session.open(&cards),
        }
        if let Some(shown) = &mut session.shown {
            shown.follow(&cards, now);
        }
        session.arena.changed();
        session.unpick_offered();
        self.shown_changes += 1;
        self.invalidate(false);
    }

    /// Cards that may say something else are read again soon, behind the badges they have. What
    /// the player typed on a card stands.
    fn read_again(&mut self, changed: Vec<u64>, now: f64) {
        let screen = &mut self.session.screen;
        for card in changed {
            if !screen.corrections.contains_key(&card) && !screen.reread.contains(&card) {
                screen.reread.push(card);
                self.session.retry_at.get_or_insert(now + UNREADABLE_RETRY_S);
            }
        }
    }

    /// The scoreboard says nothing of the cards behind it: they stay as they were.
    fn board_open(&mut self, client: Size, board: Option<Arc<riemann_vision::board::Board>>, now: f64) {
        let screen = &mut self.session.screen;
        screen.seen_at = Some(now);
        screen.incomplete_since = None;
        if !std::mem::replace(&mut screen.board, true) {
            self.session.leave_press_to_the_board();
        }
        if let Some(board) = board {
            self.session.arena.board(board);
        }
        self.visible(client);
        self.refresh_display(true);
    }

    /// The game is on screen, `client` large.
    fn visible(&mut self, client: Size) {
        if self.session.screen.client.replace(client) != Some(client) {
            self.invalidate(false);
        }
    }

    /// Nothing usable on screen, so nothing is drawn. The offer and what was shown stay: back on
    /// the same cards, the overlay is there with the first frame and a new ranking follows.
    pub(super) fn clear_screen(&mut self) {
        let screen = &mut self.session.screen;
        screen.incomplete_since = None;
        if screen.client.take().is_some() {
            self.invalidate(false);
        }
    }

    /// Titles an analysis resolved are not read again; unresolved ones are, from a newer
    /// frame, once their retry is due.
    pub(super) fn screen_learns(&mut self, analysis: &Analysis, now: f64) {
        let session = &mut self.session;
        let screen = &mut session.screen;
        let cards = screen.offer.as_ref().map_or(&[][..], |o| &o.cards[..]);
        match &analysis.offered {
            Some(offered) if offered.titles.len() == cards.len() => {
                screen.unreadable.clear();
                screen.shards.clear();
                for (index, (card, title)) in cards.iter().zip(&offered.titles).enumerate() {
                    let fingerprint = card.fingerprint();
                    let shard = offered.shards.iter().find(|(shard, _)| *shard == index);
                    if let Some(title) = title {
                        screen.titles.insert(fingerprint, title.clone());
                    } else if let Some((_, name)) = shard {
                        screen.shards.insert(fingerprint, name.clone());
                    }
                    if title.is_some() || shard.is_some() {
                        screen.read.remove(&fingerprint);
                        screen.refused.remove(&fingerprint);
                        continue;
                    }
                    // An empty read from a later frame keeps the text the player may correct.
                    let read = offered.read.get(index).cloned().flatten();
                    if let Some(read) = &read {
                        screen.read.insert(fingerprint, read.clone());
                    }
                    match offered.failed.iter().find(|(failed, _)| *failed == index).map(|(_, how)| how) {
                        Some(BackendFailure::Broken) => {
                            if let Some(read) = read {
                                screen.refused.insert(fingerprint, read);
                            }
                        }
                        // Read, so not read again: the engine asks the backend again soon.
                        Some(BackendFailure::Retry) => {}
                        // A typed title reads the same every time: it waits for a new one.
                        None if screen.corrections.contains_key(&fingerprint) => {}
                        None => screen.unreadable.push(fingerprint),
                    }
                }
            }
            _ if cards.is_empty() => screen.unreadable.clear(),
            // A failed resolve keeps the pending cards, so their retry goes on.
            _ => {}
        }
        if !screen.unreadable.is_empty() {
            self.retry_unreadable(now);
        }
    }

    /// A card gone from the screen takes no correction: the text was typed for it.
    pub(super) fn correct(&mut self, card: u64, text: String) {
        let screen = &mut self.session.screen;
        if !screen.offer.as_ref().is_some_and(|o| o.cards.iter().any(|c| c.fingerprint() == card)) {
            return;
        }
        let text = text.trim().to_owned();
        screen.titles.remove(&card);
        screen.shards.remove(&card);
        screen.readings.remove(&card);
        screen.refused.remove(&card);
        if text.is_empty() {
            screen.corrections.remove(&card);
        } else {
            screen.corrections.insert(card, text);
        }
        self.invalidate(false);
    }
}
