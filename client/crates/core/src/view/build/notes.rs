//! What happened to the build, and what has to come before the rest of it.

use super::{
    super::{
        gold::whole,
        panel::{Action, First, Mark, Note},
        piece::{Slot, of},
        why,
    },
    Panel,
};
use crate::{
    analysis::{TEAR_ID, TearState, grown_from, stacking},
    why::Points,
};

impl Panel<'_> {
    /// The Tear to buy now, before the rest.
    pub(super) fn tear(&self) -> Option<First> {
        let l = self.pen.l;
        let offer = self.items.tear.as_ref()?;
        let stacks = l.tf("panel.stacks_for", &[("item", &offer.becomes)]);
        Some(First {
            slot: Slot { coin: None, ..self.slot(&offer.tear) },
            title: l.t("panel.buy_before").to_owned(),
            name: if offer.second {
                l.tf("panel.second", &[("item", &offer.tear.name)])
            } else {
                offer.tear.name.clone()
            },
            text: match self.price(&offer.tear) {
                Some(price) => {
                    let price = l.tf("panel.price", &[("gold", &whole(l, price.left()))]);
                    format!("{price}{}{stacks}", l.t("text.next"))
                }
                None => stacks,
            },
        })
    }

    pub(super) fn notes(&self) -> Vec<Note> {
        let choice = self.chosen().or_else(|| self.swapped());
        choice.into_iter().chain(self.refused()).chain(self.waiting()).collect()
    }

    /// The build moved on to another item by itself: how much more it gives, and why.
    pub(super) fn swapped(&self) -> Option<Note> {
        let l = self.pen.l;
        let old = self.lead.replaced?;
        let new = self.items.shop.first().filter(|new| new.id != old)?;
        let before = self.items.shop.iter().find(|row| row.id == old);
        let old_name = before.map_or_else(|| self.pen.item(old).name, |row| row.name.clone());
        let scores = new.scored.as_ref().zip(before.and_then(|row| row.scored.as_ref()));
        let (piece, text) = match scores.filter(|(new, old)| new.gain > old.gain) {
            _ if new.required => (None, self.reason(new)),
            Some((new_score, old_score)) => {
                let more = (new_score.gain - old_score.gain).size(l);
                match why::difference(&new_score.account, &old_score.account, self.pen) {
                    Some((piece, cause)) => {
                        (piece, l.tf("panel.gives_more_because", &[("value", &more), ("cause", &cause)]))
                    }
                    None => (None, l.tf("panel.gives_more", &[("value", &more)])),
                }
            }
            None => (None, l.tf("panel.left_the_top", &[("item", &old_name)])),
        };
        Some(Note {
            piece: Some(piece.unwrap_or_else(|| of(new))),
            mark: Mark::Plain,
            title: l.tf("panel.took_the_place", &[("new", &new.name), ("old", &old_name)]),
            text,
            action: Some(Action { label: l.t("panel.undo").to_owned(), item: Some(old.to_owned()) }),
        })
    }

    /// The player keeps to an item the backend does not rank first.
    fn chosen(&self) -> Option<Note> {
        let l = self.pen.l;
        self.lead.wanted?;
        let kept = self.next()?;
        let suggested = self.suggested.filter(|row| row.id != kept.id)?;
        let more = suggested.scored.as_ref().zip(kept.scored.as_ref()).map(|(best, kept)| best.gain - kept.gain);
        let text = match more.filter(|more| *more > Points::default()) {
            Some(more) => l.tf("panel.would_give_more", &[("item", &suggested.name), ("value", &more.size(l))]),
            None => l.tf("panel.suggestion_is", &[("item", &suggested.name)]),
        };
        Some(Note {
            piece: Some(of(kept)),
            mark: Mark::Plain,
            title: l.tf("panel.you_kept", &[("item", &kept.name)]),
            text,
            action: Some(Action { label: l.t("panel.take_suggestion").to_owned(), item: None }),
        })
    }

    fn refused(&self) -> Option<Note> {
        let l = self.pen.l;
        let names: Vec<String> = self.items.refused.iter().map(|row| row.name.clone()).collect();
        let key = if names.len() == 1 { "panel.left_the_build" } else { "panel.left_the_build.many" };
        Some(Note {
            piece: Some(of(self.items.refused.first()?)),
            mark: Mark::Refused,
            title: l.tf(key, &[("items", &self.pen.list(&names))]),
            text: l.t("panel.not_sold_together").to_owned(),
            action: None,
        })
    }

    /// A planned item needs a Tear the shop does not sell yet.
    fn waiting(&self) -> Option<Note> {
        let l = self.pen.l;
        let path = &self.items.path;
        path.iter().find(|row| row.tear == Some(TearState::Waiting))?;
        let first = stacking(&self.items.bag)
            .or_else(|| path.iter().find(|row| !row.owned && row.tear.is_some()).map(|row| &row.id))?;
        let text = l.tf(
            "panel.second_tear_when",
            &[("item", &self.pen.item(first).name), ("grown", &self.pen.item(grown_from(first)).name)],
        );
        Some(Note {
            piece: Some(self.pen.item(TEAR_ID)),
            mark: Mark::Waiting,
            title: l.t("panel.second_tear_waits").to_owned(),
            text,
            action: None,
        })
    }
}
