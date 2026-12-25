//! What the overlay shows, against the cards on screen now.

use riemann_vision::{Card, Followed, Offer, stabilize};

use super::{Engine, INCOMPLETE_GRACE_S, Session};
use crate::{
    analysis::{Analysis, Items, Standing},
    api::LiveMapping,
    i18n::Locale,
};

/// An analysis and the cards it ranked, by fingerprint: its badges are drawn on those alone, so
/// a reroll takes one badge away and leaves the others as they are.
#[derive(Debug, Clone)]
pub(super) struct Shown {
    pub analysis: Box<Analysis>,
    cards: Vec<u64>,
    /// Since when it is behind the screen: a card it ranked was replaced, or the last reading
    /// came out worse.
    behind_since: Option<f64>,
}

impl Shown {
    pub fn new(analysis: Box<Analysis>, cards: Vec<u64>) -> Self {
        Self { analysis, cards, behind_since: None }
    }

    /// Whether the card on screen at `index` is the one ranked there.
    pub fn ranks(&self, index: usize, card: u64) -> bool {
        self.cards.get(index) == Some(&card)
    }

    /// The cards on screen changed. Once none of them is ranked there is nothing to outdate.
    pub fn follow(&mut self, cards: &[u64], now: f64) {
        let ranked = |index: usize| self.analysis.standing(index) > Standing::Unread;
        let kept = cards.iter().enumerate().any(|(index, card)| self.ranks(index, *card) && ranked(index));
        if !kept {
            self.behind_since = None;
        } else if self.cards != cards {
            self.behind_since.get_or_insert(now);
        }
    }

    /// It has been behind for so long that its places no longer count.
    pub fn outdated(&self, now: f64) -> bool {
        self.behind_since.is_some_and(|at| now - at >= INCOMPLETE_GRACE_S)
    }

    /// Whether `next` says less of a card still on screen.
    fn loses_to(&self, next: &Analysis, cards: &[u64]) -> bool {
        cards
            .iter()
            .enumerate()
            .any(|(index, card)| self.ranks(index, *card) && next.standing(index) < self.analysis.standing(index))
    }

    /// Whether it stays instead of such a `next`: for a moment, as a better one may come.
    fn outlasts(&mut self, next: &Analysis, cards: &[u64], now: f64) -> bool {
        if !self.loses_to(next, cards) {
            return false;
        }
        self.behind_since.get_or_insert(now);
        !self.outdated(now)
    }
}

/// The offer that left the screen last, and what was shown of it. The scoreboard, the options and
/// the panel's own button only hide the cards: back again, they have their badges at once.
#[derive(Debug)]
pub(super) struct Closed {
    offer: Offer,
    shown: Shown,
}

/// The item the panel leads with, from one analysis to the next.
#[derive(Debug)]
pub(super) struct Course {
    item: String,
    /// The Legendaries owned then: after a purchase the question is another one.
    owned: Vec<String>,
    /// The item it took the place of, and when.
    pub moved: Option<(String, f64)>,
}

impl Course {
    fn follow(last: Option<Self>, items: &mut Items, catalog: &LiveMapping, locale: Locale, now: f64) -> Option<Self> {
        if items.complete || !items.builds.is_empty() {
            return None;
        }
        let owned: Vec<String> = items.owned().map(str::to_owned).collect();
        let last = last.filter(|last| last.owned == owned);
        if let Some(held) = last.as_ref().and_then(|last| items.holding(&last.item, catalog, locale)) {
            *items = held;
        }
        let item = items.shop.first()?.id.clone();
        let moved = last.and_then(|last| if last.item == item { last.moved } else { Some((last.item, now)) });
        Some(Self { item, owned, moved })
    }
}

impl Session {
    /// The offer on screen, in a frame that shows these cards: the one up, else the one that
    /// closed last when every card is the same again, else a new one.
    pub(super) fn follow(&self, seen: Vec<Option<Card>>) -> Option<Followed> {
        let screen = &self.screen;
        let waiting = |card: u64| screen.unreadable.contains(&card) || screen.reread.contains(&card);
        let closed = self.closed.as_ref().filter(|_| screen.offer.is_none() && seen.iter().all(Option::is_some));
        closed
            .and_then(|closed| {
                stabilize(Some(&closed.offer), seen.clone(), waiting).filter(|f| f.offer.key() == closed.offer.key())
            })
            .or_else(|| stabilize(screen.offer.as_ref(), seen, waiting))
    }

    /// The offer left the screen. What is known of its cards waits for it to come back; the
    /// Build panel stays up without their badges.
    pub(super) fn close(&mut self, offer: Offer) {
        self.closed = self.shown.clone().map(|shown| Closed { offer: offer.hidden(), shown });
        if let Some(shown) = &mut self.shown {
            shown.cards.clear();
        }
    }

    /// An offer opened. The one that closed last goes on from where it was. Any other starts from
    /// nothing: a card with the same title in the same place may have other numbers.
    pub(super) fn open(&mut self, cards: &[u64]) {
        let Some(closed) = self.closed.take().filter(|closed| closed.offer.key().fingerprints == cards) else {
            return self.screen.keep_only(&[]);
        };
        let mut back = closed.shown;
        // The Build panel may have moved on in the meantime.
        if let Some(items) = self.shown.take().and_then(|shown| shown.analysis.items) {
            back.analysis.items = Some(items);
        }
        self.shown = Some(back);
    }
}

impl Engine {
    /// The player settles what to buy next. Nothing is asked again: it changes no ranking.
    pub(super) fn want(&mut self, item: Option<String>) {
        let Some(items) = self.session.shown.as_ref().and_then(|shown| shown.analysis.items.as_ref()) else { return };
        let known = |id: &String| {
            self.catalog.as_ref().is_some_and(|catalog| catalog.item_classes.contains_key(id)) && !items.owns(id)
        };
        if item.as_ref().is_some_and(|id| !known(id)) {
            return;
        }
        let suggested = items.shop.first().map(|row| row.id.as_str());
        self.session.picks.wanted = item.filter(|id| Some(id.as_str()) != suggested);
        if let Some(course) = &mut self.session.course {
            course.moved = None;
        }
        self.shown_changes += 1;
    }

    /// The Build panel changes with the click; the analysis it asks for completes it.
    pub(super) fn follow_build(&mut self, build: Option<Vec<String>>) {
        self.session.picks.selected_core_build = build;
        self.session.picks.wanted = None;
        self.session.course = None;
        self.invalidate(false);
        let Session { shown, picker, picks, .. } = &mut self.session;
        let Some((items, catalog, locale)) = shown.as_mut().and_then(|shown| {
            let Analysis { items, catalog, locale, .. } = &mut *shown.analysis;
            Some((items.as_mut()?, catalog, *locale))
        }) else {
            return;
        };
        match &picks.selected_core_build {
            Some(ids) => {
                let followed = items.following(ids, catalog, locale);
                let before = std::mem::replace(items, followed);
                if !before.builds.is_empty() {
                    *picker = Some(Box::new(before));
                }
            }
            // Bought something since: what was on offer then is no longer.
            None => match picker.take().filter(|picker| picker.owned().eq(items.owned())) {
                Some(picker) => *items = *picker,
                None => items.selected_build = None,
            },
        }
        self.shown_changes += 1;
    }

    /// Shows a new analysis, unless it knows less of the cards on screen (a new card read
    /// mid-animation, a backend that failed once): that waits a moment for a better one.
    pub(super) fn replace_shown(&mut self, mut analysis: Box<Analysis>, now: f64) {
        let Session { shown, screen, failures, .. } = &mut self.session;
        let cards = screen.fingerprints();
        let outlasts = shown.as_mut().is_some_and(|shown| shown.outlasts(&analysis, &cards, now));
        // The next reading most often has the card that this one misses, and every place could change with it.
        let early = *failures == 1 && !screen.unreadable.is_empty();
        if outlasts || early {
            return;
        }
        let Analysis { items, catalog, locale, .. } = &mut *analysis;
        if let Some(items) = items {
            let last = self.session.course.take();
            self.session.course = Course::follow(last, items, catalog, *locale, now);
        }
        self.show(Some(analysis));
    }
}
