//! Captured frames: the client's size, the offered cards and their titles.

use riemann_vision::{Blocked, Panel, stabilize};

use super::{Capture, Engine, INCOMPLETE_GRACE_S, SAMPLE_MAX_AGE_S, Screen, Status, UNREADABLE_RETRY_S};
use crate::{
    analysis::{Analysis, BackendFailure},
    rules::DisplayState,
};

impl Screen {
    /// What a catalog that is gone said of the cards: an id may have moved, and a text it
    /// refused may resolve now.
    pub(super) fn forget_titles(&mut self) {
        self.titles.clear();
        self.refused.clear();
    }
}

impl Engine {
    pub(super) fn on_capture(&mut self, game: u64, capture: Capture, now: f64) {
        if game != self.matches || !self.focused() || self.session.game.is_none() {
            return;
        }
        let (client, panel) = match capture {
            Capture::Seen { client, panel } => (client, panel),
            Capture::Missed if self.holds_through_miss(now) => return,
            Capture::Missed | Capture::Unusable => return self.clear_screen(),
        };
        let screen = &mut self.session.screen;
        screen.seen_at = Some(now);
        let (offer, blocked) = match panel {
            // A flickering title keeps its card, so the offer key holds.
            Panel::Offer(offer) => (Some(stabilize(screen.offer.as_ref(), offer, &screen.unreadable)), None),
            Panel::Blocked(blocked) => (None, Some(blocked)),
            Panel::None => (None, None),
        };
        if blocked == Some(Blocked::Incomplete) && screen.client == Some(client) && screen.offer.is_some() {
            let since = *screen.incomplete_since.get_or_insert(now);
            if now - since < INCOMPLETE_GRACE_S {
                return;
            }
        }
        screen.incomplete_since = None;
        if blocked == Some(Blocked::UnsupportedLayout) {
            self.status = Status::Blocked(Blocked::UnsupportedLayout);
            screen.offer = None;
            screen.corrections.clear();
            screen.blocked = blocked;
            self.clear_screen();
            return self.refresh_display(true);
        }
        screen.blocked = blocked;
        let key = |o: &riemann_vision::Offer| o.key();
        if offer.as_ref().map(key) == screen.offer.as_ref().map(key) {
            // The same cards; an unreadable one may carry a newer image.
            screen.offer = offer;
        } else {
            let fingerprints: Vec<u64> = offer.iter().flat_map(|o| o.cards.iter().map(|c| c.fingerprint())).collect();
            screen.titles.retain(|fp, _| fingerprints.contains(fp));
            screen.corrections.retain(|fp, _| fingerprints.contains(fp));
            screen.read.retain(|fp, _| fingerprints.contains(fp));
            screen.refused.retain(|fp, _| fingerprints.contains(fp));
            screen.unreadable.retain(|fp| fingerprints.contains(fp));
            screen.offer = offer;
            if let Some(shown) = &mut self.session.shown {
                shown.offered = None;
                self.shown_changes += 1;
            }
            self.invalidate(false);
        }
        if self.session.screen.client != Some(client) {
            self.session.screen.client = Some(client);
            self.invalidate(true);
        }
        self.refresh_display(true);
    }

    /// A failed grab while the Build panel shows: the screen did not change that fast.
    fn holds_through_miss(&self, now: f64) -> bool {
        let session = &self.session;
        session.shown.is_some()
            && matches!(session.display, DisplayState::Shop | DisplayState::Chip)
            && session.screen.seen_at.is_some_and(|at| now - at < SAMPLE_MAX_AGE_S)
    }

    /// Nothing usable on screen. The offer stays: back on the same cards, their titles and
    /// corrections still hold.
    pub(super) fn clear_screen(&mut self) {
        let screen = &mut self.session.screen;
        screen.incomplete_since = None;
        if screen.client.take().is_some() {
            self.invalidate(true);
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
                for (index, (card, title)) in cards.iter().zip(&offered.titles).enumerate() {
                    let fingerprint = card.fingerprint();
                    if let Some(title) = title {
                        screen.titles.insert(fingerprint, title.clone());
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
            let due = now + UNREADABLE_RETRY_S;
            session.retry_at = Some(session.retry_at.map_or(due, |at| at.min(due)));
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
        screen.refused.remove(&card);
        if text.is_empty() {
            screen.corrections.remove(&card);
        } else {
            screen.corrections.insert(card, text);
        }
        self.invalidate(false);
    }
}
