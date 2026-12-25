//! What the player picks: the card pressed last, once the panel closes.

use riemann_vision::Offer;

use super::{Engine, MAX_CHOSEN, Session, kept::Picks};
use crate::{
    arena::{Action, Choice},
    view::{DesignPoint, DesignRect},
};

/// A press on a card that leaves every card in place this long picked nothing.
const PICK_S: f64 = 2.0;

/// How long before the panel closed the cursor may have left the card picked: a grab takes a
/// moment to see it closed.
const LEFT_S: f64 = 1.0;

/// How the player showed the card.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Sign {
    Pressed {
        at: f64,
    },
    /// The cursor is over it, or was until `left`. Only from a game that hides the mouse buttons.
    Pointed {
        left: Option<f64>,
    },
}

/// The offered card the player last pressed.
#[derive(Debug)]
pub(super) struct Press {
    index: usize,
    /// The card's identity on screen.
    card: u64,
    /// What it is, as soon as that is known.
    meaning: Option<Meaning>,
    sign: Sign,
}

impl Press {
    /// Whether the panel still up at `now` means it picked nothing.
    fn refused(&self, now: f64) -> bool {
        matches!(self.sign, Sign::Pressed { at } if now - at > PICK_S) || self.passed_over(now)
    }

    fn passed_over(&self, now: f64) -> bool {
        matches!(self.sign, Sign::Pointed { left: Some(left) } if now - left > LEFT_S)
    }
}

#[derive(Debug)]
pub(super) enum Meaning {
    /// As the Arena recommendation shown tells it.
    Ranked(Box<Choice>),
    /// The augment its title resolved to.
    Titled(String),
    /// The same for a card to give up.
    GivenUp(String),
}

impl Session {
    fn meaning(&self, index: usize, card: u64) -> Option<Meaning> {
        self.shown
            .as_ref()
            .filter(|shown| shown.ranks(index, card))
            .and_then(|shown| shown.analysis.arena.as_ref())
            .and_then(|result| result.decision.ranked.iter().find(|choice| choice.index == Some(index)))
            .map(|choice| Meaning::Ranked(Box::new(choice.clone())))
            .or_else(|| {
                let (augment, _) = self.screen.titles.get(&card)?;
                let removal = self.screen.offer.as_ref().is_some_and(Offer::removal);
                Some(if removal { Meaning::GivenUp(augment.clone()) } else { Meaning::Titled(augment.clone()) })
            })
    }

    /// A new frame; `complete` has the offer when every card in it is readable. Then a press this
    /// old, or on a card since replaced, picked nothing. Before that the panel may be closing: a
    /// light sweeps over the card picked and makes it look like another.
    pub(super) fn follow_press(&mut self, complete: Option<&Offer>, now: f64) {
        if let Some(offer) = complete {
            let there = |press: &Press| offer.cards.get(press.index).is_some_and(|c| c.fingerprint() == press.card);
            self.press.take_if(|press| press.refused(now) || !there(press));
        }
        let unknown = self.press.as_ref().filter(|press| press.meaning.is_none());
        let meaning = unknown.and_then(|press| self.meaning(press.index, press.card));
        if let Some(press) = self.press.as_mut().filter(|_| meaning.is_some()) {
            press.meaning = meaning;
        }
    }

    /// The scoreboard covers the cards, and shows what an augment pressed just before changed.
    pub(super) fn leave_press_to_the_board(&mut self) {
        self.press.take_if(|press| match &press.meaning {
            Some(Meaning::Ranked(choice)) => matches!(choice.action, Action::New | Action::Upgrade | Action::Remove),
            Some(Meaning::Titled(_) | Meaning::GivenUp(_)) | None => true,
        });
    }

    /// An augment on offer again was not picked: the scoreboard or the options hid the cards
    /// right after a press the game did not take.
    pub(super) fn unpick_offered(&mut self) -> bool {
        let Self { screen, picks: Picks { learned, chosen, .. }, .. } = self;
        let cards = screen.offer.iter().flat_map(|offer| &offer.cards);
        let offered: Vec<&String> =
            cards.filter_map(|card| screen.titles.get(&card.fingerprint())).map(|(augment, _)| augment).collect();
        let before = learned.len();
        chosen.retain(|augment| !learned.contains(augment) || !offered.contains(&augment));
        learned.retain(|augment| !offered.contains(&augment));
        learned.len() != before
    }
}

impl Engine {
    pub(super) fn on_press(&mut self, point: DesignPoint, now: f64) {
        if let Some(press) = self.press_at(point, Sign::Pressed { at: now }) {
            self.session.press = Some(press);
        }
    }

    pub(super) fn on_point(&mut self, point: Option<DesignPoint>, now: f64) {
        let Some(point) = point else {
            self.session.press.take_if(|press| matches!(press.sign, Sign::Pointed { .. }));
            return;
        };
        let over = self.press_at(point, Sign::Pointed { left: None });
        let press = &mut self.session.press;
        if over.is_some() {
            *press = over;
        } else if let Some(Press { sign: Sign::Pointed { left }, .. }) = press {
            left.get_or_insert(now);
        }
    }

    /// The card under `point`.
    fn press_at(&self, point: DesignPoint, sign: Sign) -> Option<Press> {
        let screen = &self.session.screen;
        if !self.focused() || screen.board {
            return None;
        }
        let (offer, client) = (screen.offer.as_ref()?, screen.client?);
        let index = offer.cards.iter().position(|c| DesignRect::of(c.bounds, client).contains(point))?;
        let card = offer.cards[index].fingerprint();
        Some(Press { index, card, meaning: self.session.meaning(index, card), sign })
    }

    /// The panel closed: the card pressed last was picked. A reroll or a hover is not a pick.
    pub(super) fn picked(&mut self, now: f64) {
        let Some(meaning) =
            self.session.press.take().filter(|press| !press.passed_over(now)).and_then(|press| press.meaning)
        else {
            return;
        };
        if self.session.game.as_ref().is_some_and(|game| game.arena.is_some()) {
            return self.arena_picked(meaning);
        }
        let Meaning::Titled(augment) = meaning else {
            return;
        };
        let session = &mut self.session;
        if session.picks.chosen.len() < MAX_CHOSEN && !session.picks.chosen.contains(&augment) {
            session.picks.chosen.push(augment.clone());
            session.picks.learned.push(augment);
            self.bind_first_legendary();
            self.invalidate(false);
        }
    }
}
