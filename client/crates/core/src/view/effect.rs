//! What taking a card does to the build.

use serde::Serialize;

use super::{
    offer::Ranked,
    piece::{Coin, CoinState, Piece, Place, Slot, of},
};
use crate::{
    analysis::{Badge, Items, Trio},
    why::{Points, Tone},
};

/// Items whose change is worth a line of its own.
const CHANGES: usize = 3;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Change {
    pub piece: Piece,
    /// Said under the name: that it is new to the build.
    pub detail: String,
    /// What the card adds to the item.
    pub value: String,
    pub tone: Tone,
}

/// Three augments that win more together.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TrioView {
    /// Each with whether the player would have it.
    pub pieces: Vec<(Piece, bool)>,
    pub title: String,
    pub text: String,
}

/// What taking a card does to the build.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Effect {
    pub id: String,
    pub title: String,
    pub text: String,
    pub slots: Vec<Slot>,
    pub changes: Vec<Change>,
    pub trio: Option<TrioView>,
    pub place: String,
}

impl Ranked<'_> {
    pub(super) fn effect(&self, badge: &Badge) -> Effect {
        let (l, pen) = (self.pen.l, self.pen);
        let first = badge.shop.first();
        // A build the player picked holds: only an item the augment works with gets ahead of it.
        let holds = |items: &Items| items.selected_build.is_some() && first.is_some_and(|pivot| !pivot.asked);
        // An item that passes the panel's own without the card is no doing of the card.
        let ranked = self.items.and_then(|items| items.ranked_first.as_deref());
        let new = first
            .filter(|pivot| self.next().is_some_and(|next| next != pivot.row.id) && ranked != Some(&pivot.row.id))
            .filter(|_| !self.wanted && !self.items.is_some_and(holds));
        let changed =
            self.items.zip(new).map(|(items, pivot)| (pivot, items.leading_with(&pivot.row.id, pen.names.mapping, l)));
        let text = match (self.items, new) {
            (Some(items), Some(pivot)) => {
                let next = items.shop.first().map(|row| row.name.as_str()).unwrap_or_default();
                let known = items.shop.iter().chain(&items.path).any(|row| row.id == pivot.row.id);
                let key = if known { "offer.goes_ahead" } else { "offer.enters" };
                l.tf(key, &[("item", &pivot.row.name), ("next", next)])
            }
            _ if first.is_none() => l.t("offer.inventory_full").to_owned(),
            _ => l.t("offer.same_build").to_owned(),
        };
        let slots = self.items.map(|items| {
            let coin = new.map(|pivot| (pivot.row.id.as_str(), badge.id.as_str()));
            self.slots(changed.as_ref().map_or(items, |(_, items)| items), coin)
        });
        Effect {
            id: badge.id.clone(),
            title: l.tf("offer.if_taken", &[("name", &badge.name)]),
            text,
            slots: slots.unwrap_or_default(),
            changes: self.changes(badge),
            trio: badge.trio.as_ref().map(|trio| self.trio(badge, trio)),
            place: badge
                .place
                .map(|(rank, total)| l.tf("offer.place", &[("rank", &rank.to_string()), ("total", &total.to_string())]))
                .unwrap_or_default(),
        }
    }

    /// The build with the card taken; `coin`: the item it moved ahead, and the card.
    fn slots(&self, items: &Items, coin: Option<(&str, &str)>) -> Vec<Slot> {
        let next = items.shop.first().map(|row| row.id.as_str());
        let mut slots = items.slots(self.pen, |row| {
            let place = if next == Some(row.id.as_str()) { Place::Next } else { Place::Later };
            self.pen.slot(row, place, None)
        });
        if let Some((item, augment)) = coin
            && let Some(slot) = slots.iter_mut().find(|slot| slot.piece.as_ref().is_some_and(|p| p.id == item))
        {
            slot.coin = Some(Coin { piece: self.pen.augment(augment), state: CoinState::Augment });
        }
        slots
    }

    /// How much more, or less, the next items are worth with the card.
    fn changes(&self, badge: &Badge) -> Vec<Change> {
        let l = self.pen.l;
        let Some(items) = self.items else { return Vec::new() };
        let now = |id: &str| items.shop.iter().find(|row| row.id == id);
        badge
            .shop
            .iter()
            .filter_map(|pivot| {
                let change = match now(&pivot.row.id).and_then(|row| row.scored.as_ref()) {
                    Some(scored) => pivot.gain? - scored.gain,
                    None if pivot.asked => Points::default(),
                    None => return None,
                };
                (pivot.asked || change != Points::default()).then(|| Change {
                    piece: of(&pivot.row),
                    detail: if now(&pivot.row.id).is_none() { l.t("offer.new_item").to_owned() } else { String::new() },
                    value: if change == Points::default() { String::new() } else { change.text(l) },
                    tone: change.tone(),
                })
            })
            .take(CHANGES)
            .collect()
    }

    fn trio(&self, badge: &Badge, trio: &Trio) -> TrioView {
        let (l, pen) = (self.pen.l, self.pen);
        let with = trio.partners.iter().map(|id| (pen.augment(id), !trio.missing.contains(id)));
        let names = |ids: &[String]| pen.list(&ids.iter().map(|id| pen.augment(id).name).collect::<Vec<_>>());
        let gain = trio.gain.filter(|gain| *gain != Points::default()).map(|gain| gain.text(l));
        let record =
            l.tf("offer.trio.record", &[("rate", &pen.percent(trio.rate)), ("games", &l.games(f64::from(trio.games)))]);
        let title = if trio.completed {
            l.tf("offer.trio.completes", &[("names", &names(&trio.partners))])
        } else {
            l.tf("offer.trio.lacks", &[("names", &names(&trio.missing))])
        };
        let text = match (gain, trio.completed) {
            (Some(gain), true) => l.tf("offer.trio.gain", &[("gain", &gain), ("record", &record)]),
            (Some(gain), false) => l.tf("offer.trio.gain_if", &[("gain", &gain), ("record", &record)]),
            (None, _) => record,
        };
        TrioView { pieces: std::iter::once((pen.augment(&badge.id), true)).chain(with).collect(), title, text }
    }
}
