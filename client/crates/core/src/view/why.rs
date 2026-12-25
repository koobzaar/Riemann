//! The card that says where an item's number comes from.

use serde::Serialize;

use super::piece::{Pen, Piece, Scale, Shape, Spread};
use crate::{
    analysis::Scored,
    api::EntityKind,
    i18n::Sign,
    why::{Account, Cause, Note, Points, Row, Tone, bars, phrase},
};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WhyRow {
    pub piece: Option<Piece>,
    pub text: String,
    /// Said small after the text: the games behind the number.
    pub detail: String,
    pub points: String,
    pub tone: Tone,
    /// Empty where the backend counts none.
    pub damage: String,
    /// Where the bar starts and how wide it is, as shares of the column.
    pub bar: (f64, f64),
}

/// A number the account does not add up: a label and its value.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Fact {
    pub label: String,
    pub value: String,
    pub tone: Tone,
}

/// How sure it is that this pick beats the next.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Versus {
    pub text: String,
    pub tie: Option<String>,
    pub zero: f64,
    pub lines: [(String, Spread); 2],
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WhyCard {
    pub piece: Piece,
    pub title: String,
    /// The heads of the two number columns.
    pub columns: (String, String),
    pub rows: Vec<WhyRow>,
    /// The same total in few rows, for a column short of room; empty when `rows` are few.
    pub brief: Vec<WhyRow>,
    pub total: Option<WhyRow>,
    pub versus: Option<Versus>,
    pub facts: Vec<Fact>,
    pub notes: Vec<Note>,
}

impl WhyCard {
    pub(super) fn plain(piece: Piece, pen: Pen<'_>) -> Self {
        Self {
            title: pen.l.tf("why.title", &[("name", &piece.name)]),
            piece,
            columns: (String::new(), String::new()),
            rows: Vec::new(),
            brief: Vec::new(),
            total: None,
            versus: None,
            facts: Vec::new(),
            notes: Vec::new(),
        }
    }

    pub(super) fn of(piece: Piece, scored: &Scored, tie: bool, pen: Pen<'_>) -> Self {
        let l = pen.l;
        let end = if tie { l.t("text.next") } else { "" };
        let versus = scored.over.as_ref().map(|over| {
            let chance = l.tf("why.chance", &[("chance", &pen.percent(over.chance)), ("name", &over.name)]);
            let scale = Scale::SHOP.holding([scored.gain, over.gain]);
            Versus {
                text: format!("{chance}{end}"),
                tie: tie.then(|| l.t("why.tie").to_owned()),
                zero: scale.at(0.0),
                lines: [
                    (piece.name.clone(), scale.spread(scored.gain, scored.range)),
                    (over.name.clone(), scale.spread(over.gain, over.range)),
                ],
            }
        });
        Self {
            versus,
            notes: scored.notes.clone(),
            ..Self::account(piece, &scored.account, scored.games.as_deref(), pen)
        }
    }

    pub(super) fn account(piece: Piece, account: &Account, games: Option<&str>, pen: Pen<'_>) -> Self {
        let l = pen.l;
        let augment = piece.shape == Shape::Glyph;
        let draw = |rows: &[Row], short: bool| -> (Vec<WhyRow>, (f64, f64)) {
            let mut bars = bars(rows, account.total);
            let total = bars.pop().unwrap_or_default();
            let drawn = rows.iter().zip(bars).map(|(row, bar)| why_row(row, bar, games, short, augment, pen)).collect();
            (drawn, total)
        };
        let (rows, bar) = draw(&account.rows, false);
        let short = account.brief();
        let brief = if short.len() < rows.len() { draw(&short, true).0 } else { Vec::new() };
        let any = rows.iter().any(|row| !row.damage.is_empty());
        let damage = account.damage.filter(|damage| any || *damage != 0);
        Self {
            columns: (
                l.t("why.win").to_owned(),
                if any || damage.is_some() { l.t("why.damage").to_owned() } else { String::new() },
            ),
            total: Some(WhyRow {
                piece: None,
                text: l.t("why.total").to_owned(),
                detail: String::new(),
                points: account.total.text(l),
                tone: account.total.tone(),
                damage: damage.map(|damage| percent(damage, pen)).unwrap_or_default(),
                bar,
            }),
            rows,
            brief,
            ..Self::plain(piece, pen)
        }
    }
}

pub(super) fn percent(damage: i32, pen: Pen<'_>) -> String {
    format!("{}%", pen.l.number(f64::from(damage), 0, Sign::Always))
}

fn why_row(row: &Row, bar: (f64, f64), games: Option<&str>, short: bool, augment: bool, pen: Pen<'_>) -> WhyRow {
    let l = pen.l;
    let mut detail = String::new();
    let (piece, text) = match &row.cause {
        Cause::Games => {
            games.unwrap_or_default().clone_into(&mut detail);
            (None, l.t(if games.is_some() { "why.games" } else { "why.expected" }).to_owned())
        }
        Cause::With { id, kind } => {
            let piece = pen.piece(id, *kind);
            let name = piece.name.clone();
            (Some(piece), name)
        }
        Cause::Own => (None, l.t(if augment { "why.own_augment" } else { "why.own" }).to_owned()),
        Cause::Together => (None, l.t("why.together").to_owned()),
        Cause::Enemies => (None, l.t("why.enemies").to_owned()),
        Cause::Rule(reason) => {
            let piece = reason.related_id.as_deref().filter(|id| !id.is_empty());
            let kind = reason.related_kind.unwrap_or(EntityKind::Item);
            (piece.map(|id| pen.piece(id, kind)), phrase(reason, &pen.names).0)
        }
        Cause::Rest => (None, l.t(if short { "why.rest" } else { "why.small" }).to_owned()),
        Cause::Counted => (None, l.t("why.counted").to_owned()),
        Cause::NewItem => (None, l.t("why.new_item").to_owned()),
        Cause::Sold(id) => {
            let piece = pen.item(id);
            let text = l.tf("why.without", &[("item", &piece.name)]);
            (Some(piece), text)
        }
    };
    WhyRow {
        piece,
        text,
        detail,
        points: row.points.text(l),
        tone: row.points.tone(),
        damage: if row.damage == 0 { String::new() } else { percent(row.damage, pen) },
        bar,
    }
}

/// The two best things the player has for this pick, else what it stands on.
pub(super) fn headline(account: &Account, pen: Pen<'_>) -> Option<(Option<Piece>, String)> {
    /// Less than this is not worth a sentence.
    const WORTH_SAYING: f64 = 0.3;
    let l = pen.l;
    let mut rows: Vec<&Row> = account.rows.iter().filter(|row| row.points.value() >= WORTH_SAYING).collect();
    rows.sort_by_key(|row| std::cmp::Reverse(row.points));
    let with: Vec<Piece> = rows
        .iter()
        .filter_map(|row| match &row.cause {
            Cause::With { id, kind } => Some(pen.piece(id, *kind)),
            _ => None,
        })
        .take(2)
        .collect();
    if !with.is_empty() {
        let names: Vec<String> = with.iter().map(|piece| piece.name.clone()).collect();
        return Some((with.into_iter().next(), l.tf("panel.works_with", &[("names", &pen.list(&names))])));
    }
    // What loses more than it wins is not strong, whatever speaks for it.
    if account.total <= Points::default() {
        return None;
    }
    let own = |cause: &Cause| match cause {
        Cause::Rule(reason) => Some(phrase(reason, &pen.names).0),
        Cause::Enemies => Some(l.t("panel.against_them").to_owned()),
        Cause::Own | Cause::Together | Cause::NewItem => Some(l.t("panel.strong_alone").to_owned()),
        Cause::Games => Some(l.t("panel.wins_games").to_owned()),
        Cause::With { .. } | Cause::Rest | Cause::Counted | Cause::Sold(_) => None,
    };
    rows.iter().find_map(|row| own(&row.cause)).map(|text| (None, text))
}

/// What makes `new` better than `old`: the cause that sets them apart most, when it says something.
pub(super) fn difference(new: &Account, old: &Account, pen: Pen<'_>) -> Option<(Option<Piece>, String)> {
    let points = |account: &Account, cause: &Cause| {
        account.rows.iter().find(|row| row.cause == *cause).map_or(Points::default(), |row| row.points)
    };
    let (row, gain) = new
        .rows
        .iter()
        .filter(|row| matches!(row.cause, Cause::With { .. } | Cause::Enemies))
        .map(|row| (row, row.points - points(old, &row.cause)))
        .max_by_key(|(_, gain)| *gain)?;
    if gain <= Points::default() {
        return None;
    }
    Some(match &row.cause {
        Cause::With { id, kind } => {
            let piece = pen.piece(id, *kind);
            let text = pen.l.tf("panel.with", &[("name", &piece.name)]);
            (Some(piece), text)
        }
        _ => (None, pen.l.t("panel.gain_against").to_owned()),
    })
}
