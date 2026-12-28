//! The small drawings every part of the overlay shares: an item, augment or champion with its icon,
//! a slot of the build, and a number on a scale.

use std::collections::BTreeMap;

use serde::Serialize;

use super::price::Price;
use crate::{
    analysis::{ItemRow, TEAR_ID, TearState},
    api::{EntityKind, LiveMapping, readable_id},
    game::Match,
    i18n::{Locale, Sign},
    why::{Names, Points},
};

/// How a thing is drawn, so that its kind shows at a glance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Shape {
    /// An item.
    Square,
    /// A Tear or a champion.
    Round,
    /// An augment: line art, on a disc of its own.
    Glyph,
}

/// An item, an augment or a champion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Piece {
    pub id: String,
    pub name: String,
    pub icon: Option<String>,
    /// Drawn in place of a missing icon.
    pub letter: String,
    pub shape: Shape,
}

/// What a small coin on an item says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CoinState {
    Buy,
    Stacking,
    Waiting,
    /// The augment that lifts the item.
    Augment,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Coin {
    pub piece: Piece,
    pub state: CoinState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    Owned,
    Next,
    Later,
    /// To be sold.
    Out,
    Empty,
}

/// One of the six slots of the build.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Slot {
    pub piece: Option<Piece>,
    pub place: Place,
    /// The share of its price the player holds in components and gold, in percent.
    pub ring: Option<u32>,
    pub coin: Option<Coin>,
}

impl Slot {
    pub(super) const EMPTY: Self = Self { piece: None, place: Place::Empty, ring: None, coin: None };
}

/// Names and draws things in one language, from one catalog.
#[derive(Debug, Clone, Copy)]
pub(super) struct Pen<'a> {
    pub names: Names<'a>,
    pub l: Locale,
    /// What the game calls the champions of the match, by id.
    called: Option<&'a BTreeMap<String, String>>,
    /// The numbers of the items the player holds now.
    bag: &'a [u32],
}

impl<'a> Pen<'a> {
    pub fn new(mapping: &'a LiveMapping, locale: Locale) -> Self {
        Self { names: Names { mapping, locale }, l: locale, called: None, bag: &[] }
    }

    pub fn calling(self, called: &'a BTreeMap<String, String>) -> Self {
        Self { called: Some(called), ..self }
    }

    pub fn holding(self, bag: &'a [u32]) -> Self {
        Self { bag, ..self }
    }

    pub fn price(self, item: &str, whole: Option<u32>) -> Option<Price> {
        Price::of(item, whole?, self.bag, self.names.mapping)
    }

    pub fn piece(self, id: &str, kind: EntityKind) -> Piece {
        let (name, icon) = self.names.of(id, kind);
        named(id, name, icon, if kind == EntityKind::Augment { Shape::Glyph } else { item_shape(id) })
    }

    pub fn item(self, id: &str) -> Piece {
        self.piece(id, EntityKind::Item)
    }

    pub fn augment(self, id: &str) -> Piece {
        self.piece(id, EntityKind::Augment)
    }

    /// The catalog names champions in English only. `name`: what to call one it does not name.
    pub fn champion(self, id: &str, name: &str) -> Piece {
        let mapping = self.names.mapping;
        let told = self.called.and_then(|called| called.get(id)).or_else(|| mapping.champion_names.get(id));
        let name = told.cloned().unwrap_or_else(|| name.to_owned());
        named(id, name, mapping.champion_icons.get(id).cloned(), Shape::Round)
    }

    /// The coin of an item: its Tear, else the augment that lifts it.
    pub fn coin(self, row: &ItemRow) -> Option<Coin> {
        if let Some(tear) = row.tear {
            let state = match tear {
                TearState::Buy => CoinState::Buy,
                TearState::Stacking => CoinState::Stacking,
                TearState::Waiting => CoinState::Waiting,
            };
            return Some(Coin { piece: self.item(TEAR_ID), state });
        }
        let augment = row.augment.as_deref().filter(|_| !row.owned)?;
        Some(Coin { piece: self.augment(augment), state: CoinState::Augment })
    }

    pub fn slot(self, row: &ItemRow, place: Place, ring: Option<u32>) -> Slot {
        Slot { piece: Some(of(row)), place, ring, coin: self.coin(row) }
    }

    /// `62%` of a share.
    pub fn percent(self, share: f64) -> String {
        format!("{}%", self.l.number(share * 100.0, 0, Sign::Negative))
    }

    /// `A e B`
    pub fn list(self, names: &[String]) -> String {
        match names {
            [] => String::new(),
            [only] => only.clone(),
            [first @ .., last] => self.l.tf("panel.and", &[("a", &first.join(self.l.t("text.comma"))), ("b", last)]),
        }
    }
}

/// The champion played, called as the game calls it.
pub(crate) fn champion(game: &Match, catalog: Option<&LiveMapping>) -> Piece {
    let id = catalog.and_then(|catalog| catalog.champions.get(&game.alias)).unwrap_or(&game.alias);
    let icon = catalog.and_then(|catalog| catalog.champion_icons.get(id)).cloned();
    named(id, game.champion.clone(), icon, Shape::Round)
}

/// An augment held, which can be from before the catalog came.
pub(crate) fn augment(id: &str, catalog: Option<&LiveMapping>, locale: Locale) -> Piece {
    catalog
        .map_or_else(|| named(id, readable_id(id), None, Shape::Glyph), |catalog| Pen::new(catalog, locale).augment(id))
}

fn item_shape(id: &str) -> Shape {
    if id == TEAR_ID { Shape::Round } else { Shape::Square }
}

pub(super) fn named(id: &str, name: String, icon: Option<String>, shape: Shape) -> Piece {
    let letter = name.chars().next().map(String::from).unwrap_or_default();
    Piece { id: id.to_owned(), name, icon, letter, shape }
}

pub(super) fn of(row: &ItemRow) -> Piece {
    named(&row.id, row.name.clone(), row.icon.clone(), item_shape(&row.id))
}

/// A number and its likely range, as shares of the width of a scale.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Spread {
    pub low: f64,
    pub high: f64,
    pub at: f64,
}

/// A scale in points of win rate. Its ends stay put, so one list compares with the next, unless a
/// number would fall outside; a range that goes beyond is cut.
#[derive(Debug, Clone, Copy)]
pub(super) struct Scale {
    from: f64,
    to: f64,
}

impl Scale {
    pub const SHOP: Self = Self { from: -4.0, to: 12.0 };
    pub const OFFER: Self = Self { from: -4.0, to: 8.0 };

    pub fn holding(self, gains: impl IntoIterator<Item = Points>) -> Self {
        gains.into_iter().map(Points::value).fold(self, |scale, gain| Self {
            from: scale.from.min((gain - 1.0).floor()),
            to: scale.to.max((gain + 1.0).ceil()),
        })
    }

    pub fn at(self, points: f64) -> f64 {
        let share = (points.clamp(self.from, self.to) - self.from) / (self.to - self.from);
        (share * 1000.0).round() / 1000.0
    }

    /// Without a range, the number stands alone.
    pub fn spread(self, gain: Points, range: Option<(Points, Points)>) -> Spread {
        let (low, high) = range.unwrap_or((gain, gain));
        Spread { low: self.at(low.value()), high: self.at(high.value()), at: self.at(gain.value()) }
    }
}
