//! What surrounds the cards on offer: a badge over each, what the build becomes with it, and how
//! they compare.

use serde::Serialize;

use super::{
    Around, DesignRect,
    effect::Effect,
    panel::Held,
    piece::{Pen, Piece, Scale, Spread, of},
    why::{self, WhyCard, percent},
};
use crate::{
    analysis::{Badge, Doubt, Items, Offered},
    why::Tone,
};

/// In points of win rate: with the best card under this, another set of cards would do better.
const WORTH_TAKING: f64 = 0.5;

/// Over one card.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BadgeView {
    pub card: DesignRect,
    /// What the card offers; empty when it could not be read.
    pub id: String,
    /// The card to take stands out from the others.
    pub best: bool,
    pub tag: String,
    pub tag_tone: Tone,
    pub piece: Option<Piece>,
    pub line: String,
    /// What the table beside the cards says of it, for an offer that leaves no room for one.
    pub extra: String,
    pub value: String,
    /// What the value counts, where it is not what the badges always show.
    pub unit: String,
    pub tone: Tone,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TableRow {
    pub id: String,
    pub name: String,
    pub detail: String,
    pub spread: Option<Spread>,
    pub values: Vec<(String, Tone)>,
}

/// The cards side by side, in the order they are on screen.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Table {
    pub columns: Vec<String>,
    /// Where the zero of the spreads is; `None` without spreads.
    pub zero: Option<f64>,
    pub rows: Vec<TableRow>,
}

/// Something about the offer as a whole.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Notice {
    pub title: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OfferView {
    pub notice: Option<Notice>,
    pub effects: Vec<Effect>,
    pub table: Option<Table>,
    pub why: Vec<WhyCard>,
    pub held: Option<Held>,
}

/// The badge of a card the player has to name.
pub(super) fn asked(card: DesignRect, why: &str, pen: Pen<'_>) -> BadgeView {
    BadgeView {
        card,
        id: String::new(),
        best: false,
        tag: pen.l.t(why).to_owned(),
        tag_tone: Tone::Plain,
        piece: None,
        line: pen.l.t("offer.name_it").to_owned(),
        extra: String::new(),
        value: String::new(),
        unit: String::new(),
        tone: Tone::Muted,
    }
}

/// How a card stands among the ones offered with it.
pub(super) struct Rank {
    /// From 1, the best.
    pub place: usize,
    /// What the best one is told, as a locale key.
    pub first: &'static str,
    pub trap: bool,
    /// One of the best two, and too close to the other.
    pub tie: bool,
    /// What every card is told when none is worth taking, as a locale key.
    pub poor: Option<&'static str>,
    /// Another card is unread, and could be the best.
    pub partial: bool,
    /// Another card has taken the place of one: the order is about to change.
    pub outdated: bool,
}

impl Rank {
    pub fn best(&self) -> bool {
        self.place == 1 && self.poor.is_none() && !self.outdated
    }

    pub fn tag(&self, pen: Pen<'_>) -> (String, Tone) {
        let l = pen.l;
        // The best of the three is still the one to take: its own line says what it is.
        if self.trap && self.place > 1 {
            return (l.t("offer.trap").to_owned(), Tone::Down);
        }
        if self.outdated {
            return (l.t("offer.reading").to_owned(), Tone::Muted);
        }
        if let Some(key) = self.poor {
            return (l.t(key).to_owned(), Tone::Plain);
        }
        if self.partial {
            let key = if self.place == 1 { "offer.best_read" } else { "offer.behind" };
            return (l.t(key).to_owned(), Tone::Plain);
        }
        if self.tie {
            return (l.t("offer.tie").to_owned(), Tone::Tie);
        }
        if self.place == 1 {
            return (l.t(self.first).to_owned(), Tone::Plain);
        }
        let place = l.lookup(&format!("offer.rank.{}", self.place)).map(str::to_owned);
        (place.unwrap_or_else(|| self.place.to_string()), Tone::Plain)
    }
}

pub(super) fn offer(
    offered: &Offered,
    items: Option<&Items>,
    wanted: bool,
    chosen: &[String],
    cards: &[Option<DesignRect>],
    around: Around,
    pen: Pen<'_>,
) -> (Vec<BadgeView>, Option<OfferView>) {
    let l = pen.l;
    let best_gain = offered.badges.first().and_then(|badge| badge.scored.as_ref()).map(|scored| scored.gain.value());
    let lower_half = |badge: &Badge| badge.place.is_none_or(|(rank, total)| rank * 2 > total);
    let weak = best_gain.is_some_and(|gain| gain < WORTH_TAKING) && offered.badges.iter().all(lower_half);
    let gains = offered.badges.iter().filter_map(|badge| badge.scored.as_ref()).map(|scored| scored.gain);
    let scale = Scale::OFFER.holding(gains);
    let ranked = Ranked { offered, items, wanted, weak, scale, around, pen };
    let at = |position: usize| cards.get(position).copied().flatten();
    // A card rerolled since is another one: nothing here is about it.
    let there: Vec<&Badge> = offered.badges.iter().filter(|badge| at(badge.position).is_some()).collect();

    let mut badges: Vec<BadgeView> =
        there.iter().filter_map(|badge| Some(ranked.badge(badge, at(badge.position)?))).collect();
    // A first reading often fails while the card is still moving: not worth a word yet.
    if around.given_up {
        let shard = |position: usize| offered.shards.iter().any(|(shard, _)| *shard == position);
        let untitled =
            offered.titles.iter().enumerate().filter(|(position, title)| title.is_none() && !shard(*position));
        badges.extend(untitled.filter_map(|(position, _)| Some(asked(at(position)?, "offer.unread", pen))));
    }
    badges.extend(offered.doubts.iter().filter_map(|(position, doubt)| {
        let why = match doubt {
            Doubt::Twice => "offer.twice",
            Doubt::Held => "offer.held",
        };
        Some(asked(at(*position)?, why, pen))
    }));
    badges.sort_by(|a, b| a.card.left.total_cmp(&b.card.left));
    if there.is_empty() {
        return (badges, None);
    }

    let mut in_place = there.clone();
    in_place.sort_by_key(|badge| badge.position);
    let held: Vec<Piece> = chosen.iter().map(|id| pen.augment(id)).collect();
    let names: Vec<String> = held.iter().map(|piece| piece.name.clone()).collect();
    let view = OfferView {
        notice: weak
            .then(|| Notice { title: l.t("offer.all_weak").to_owned(), text: l.t("offer.all_weak_text").to_owned() }),
        effects: there.iter().map(|badge| ranked.effect(badge)).collect(),
        table: Some(Table {
            columns: vec![l.t("why.win").to_owned(), l.t("why.damage").to_owned()],
            zero: Some(scale.at(0.0)),
            rows: in_place.into_iter().map(|badge| ranked.row(badge)).collect(),
        }),
        why: there
            .iter()
            .filter_map(|badge| {
                let piece = Piece { name: badge.name.clone(), ..pen.augment(&badge.id) };
                Some(WhyCard::of(piece, badge.scored.as_ref()?, badge.close_call, pen))
            })
            .collect(),
        held: (!held.is_empty()).then(|| Held {
            text: l.tf("offer.counts_with", &[("names", &pen.list(&names))]),
            pieces: held.into_iter().map(|piece| (piece, String::new())).collect(),
            note: None,
        }),
    };
    (badges, Some(view))
}

pub(super) struct Ranked<'a> {
    offered: &'a Offered,
    pub(super) items: Option<&'a Items>,
    /// The player chose the next item: no card changes it.
    pub(super) wanted: bool,
    /// No card is worth taking if there is another way.
    weak: bool,
    scale: Scale,
    around: Around,
    pub(super) pen: Pen<'a>,
}

impl Ranked<'_> {
    fn badge(&self, badge: &Badge, card: DesignRect) -> BadgeView {
        let l = self.pen.l;
        let scored = badge.scored.as_ref();
        let rank = Rank {
            place: badge.rank,
            first: "offer.rank.1",
            trap: badge.trap,
            tie: badge.rank <= 2 && self.offered.badges.first().is_some_and(|first| first.close_call),
            poor: self.weak.then_some("offer.weak"),
            partial: self.offered.partial,
            outdated: self.around.outdated,
        };
        let (tag, tag_tone) = rank.tag(self.pen);
        let (piece, line) = self.line(badge);
        BadgeView {
            card,
            id: badge.id.clone(),
            best: rank.best(),
            tag,
            tag_tone,
            piece,
            line,
            extra: self.detail(badge),
            value: scored.map(|scored| scored.gain.text(l)).unwrap_or_default(),
            unit: String::new(),
            tone: scored.map_or(Tone::Zero, |scored| scored.gain.tone()),
        }
    }

    /// `35.757 jogos, +31% de dano`
    fn detail(&self, badge: &Badge) -> String {
        let l = self.pen.l;
        let Some(scored) = &badge.scored else { return String::new() };
        let games = scored.games.clone().unwrap_or_else(|| l.t("panel.no_games").to_owned());
        match scored.account.damage.filter(|damage| *damage != 0) {
            Some(damage) => {
                l.tf("offer.games_and_damage", &[("games", &games), ("damage", &percent(damage, self.pen))])
            }
            None => games,
        }
    }

    pub(super) fn next(&self) -> Option<&str> {
        self.items.filter(|items| !items.complete)?.shop.first().map(|row| row.id.as_str())
    }

    /// The one thing worth knowing of the card before reading any table.
    fn line(&self, badge: &Badge) -> (Option<Piece>, String) {
        let (l, pen) = (self.pen.l, self.pen);
        if let Some(trio) = badge.trio.as_ref().filter(|trio| trio.completed) {
            let partners: Vec<String> = trio.partners.iter().map(|id| pen.augment(id).name).collect();
            let text = l.tf("offer.line.trio", &[("partners", &pen.list(&partners))]);
            return (trio.partners.first().map(|id| pen.augment(id)), text);
        }
        if let Some(asked) = badge.shop.iter().find(|pivot| pivot.asked) {
            let item = [("item", asked.row.name.as_str())];
            let key =
                if self.next() == Some(asked.row.id.as_str()) { "offer.line.asks_next" } else { "offer.line.asks" };
            return (Some(of(&asked.row)), l.tf(key, &item));
        }
        if badge.trap {
            return (None, l.t("offer.line.trap").to_owned());
        }
        badge
            .scored
            .as_ref()
            .and_then(|scored| why::headline(&scored.account, pen))
            .unwrap_or_else(|| (None, l.t("offer.line.none").to_owned()))
    }

    fn row(&self, badge: &Badge) -> TableRow {
        let l = self.pen.l;
        let scored = badge.scored.as_ref();
        let damage = scored.and_then(|scored| scored.account.damage);
        TableRow {
            id: badge.id.clone(),
            name: badge.name.clone(),
            detail: scored
                .map(|scored| scored.games.clone().unwrap_or_else(|| l.t("panel.no_games").to_owned()))
                .unwrap_or_default(),
            spread: scored.map(|scored| self.scale.spread(scored.gain, scored.range)),
            values: vec![
                scored.map_or((String::new(), Tone::Zero), |scored| (scored.gain.text(l), scored.gain.tone())),
                (damage.map(|damage| percent(damage, self.pen)).unwrap_or_default(), Tone::Muted),
            ],
        }
    }
}
