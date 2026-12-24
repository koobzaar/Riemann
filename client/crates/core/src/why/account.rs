//! Where a number comes from: every cause of a score once, with what it adds in win rate and in
//! damage. Both columns add up to the totals exactly as they are shown.

use super::{Points, phrase::related};
use crate::api::{EntityKind, Reason, Score};

/// Causes named one by one. The smallest beyond these are summed in [`Cause::Rest`].
const NAMED: usize = 6;

#[derive(Debug, Clone, PartialEq)]
pub enum Cause {
    /// The win rate of the games it was seen in.
    Games,
    /// Something the player already has.
    With { id: String, kind: EntityKind },
    /// The pick by itself.
    Own,
    /// What three or more picks do together.
    Together,
    /// The enemy team of this match.
    Enemies,
    /// A rule with a phrase of its own.
    Rule(Reason),
    /// Effects too small to be named, and what the backend counted without saying why.
    Rest,
    /// What the games above already hold of the pick's own effects.
    Counted,
    /// The item bought in a sale, when its own account is not known.
    NewItem,
    /// The item sold to make room.
    Sold(String),
}

impl Cause {
    pub(super) fn of(reason: &Reason) -> Self {
        match (reason.code.as_str(), related(reason)) {
            ("own_mechanics", _) => Self::Own,
            ("higher_order_mechanics", _) => Self::Together,
            ("enemy_mechanics" | "damage_matchup", _) => Self::Enemies,
            ("reference_context", _) => Self::Counted,
            ("mechanics_with", Some(id)) => {
                Self::With { id: id.to_owned(), kind: reason.related_kind.unwrap_or(EntityKind::Item) }
            }
            _ => Self::Rule(reason.clone()),
        }
    }

    fn of_power(reason: &crate::api::PowerReason) -> Self {
        match (reason.code.as_str(), reason.related_id.as_deref().filter(|id| !id.is_empty())) {
            ("own_power", _) => Self::Own,
            ("higher_order_power", _) => Self::Together,
            ("enemy_power", _) => Self::Enemies,
            ("power_with", Some(id)) => {
                Self::With { id: id.to_owned(), kind: reason.related_kind.unwrap_or(EntityKind::Item) }
            }
            _ => Self::Rest,
        }
    }

    fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Rule(a), Self::Rule(b)) => a.code == b.code && related(a) == related(b),
            _ => self == other,
        }
    }

    /// Where its row goes: the games first, what is taken back last.
    const fn place(&self) -> u8 {
        match self {
            Self::Games | Self::NewItem => 0,
            Self::With { .. } | Self::Own | Self::Together | Self::Rule(_) => 1,
            Self::Enemies => 2,
            Self::Rest => 3,
            Self::Counted => 4,
            Self::Sold(_) => 5,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub cause: Cause,
    pub points: Points,
    /// Whole percents of the damage the champion deals alone.
    pub damage: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Account {
    pub rows: Vec<Row>,
    pub total: Points,
    /// `None` when the backend did not count damage, or not of everything in the rows.
    pub damage: Option<i32>,
    /// Every effect of the pick entered the damage.
    pub complete: bool,
}

/// More than any cause is worth, in the units of a [`Share`]: past it the answer is broken.
const LARGEST: f64 = 1e6;

/// A cause before rounding: tenths of a point and percents of damage.
#[derive(Debug)]
struct Share {
    cause: Cause,
    win: f64,
    damage: f64,
}

impl Share {
    fn is_small(&self) -> bool {
        self.win.abs() < 0.5 && self.damage.abs() < 0.5
    }

    fn weight(&self) -> (f64, f64) {
        (self.win.abs(), self.damage.abs())
    }

    fn makes_sense(&self) -> bool {
        self.win.abs() <= LARGEST && self.damage.abs() <= LARGEST
    }
}

/// The shares of one score. A cause seen twice is one share.
#[derive(Debug, Default)]
struct Shares(Vec<Share>);

impl Shares {
    fn add(&mut self, cause: Cause, win: f64, damage: f64) {
        match self.0.iter_mut().find(|share| share.cause.same(&cause)) {
            Some(share) => {
                share.win += win;
                share.damage += damage;
            }
            None => self.0.push(Share { cause, win, damage }),
        }
    }

    fn sum(&self) -> (f64, f64) {
        self.0.iter().fold((0.0, 0.0), |(win, damage), share| (win + share.win, damage + share.damage))
    }

    /// Moves what has no row of its own into the rest.
    fn fold(&mut self) {
        let own_row = |share: &Share| matches!(share.cause, Cause::Games | Cause::Rest);
        self.0.sort_by(|a, b| {
            let (a_win, a_damage) = a.weight();
            let (b_win, b_damage) = b.weight();
            b_win.total_cmp(&a_win).then(b_damage.total_cmp(&a_damage))
        });
        let mut named = 0;
        let (mut kept, mut small) = (Vec::with_capacity(self.0.len()), Vec::new());
        for share in self.0.drain(..) {
            let ranked = share.cause.place() == 1;
            named += usize::from(ranked && !share.is_small());
            if !own_row(&share) && share.is_small() || ranked && named > NAMED {
                small.push(share);
            } else {
                kept.push(share);
            }
        }
        self.0 = kept;
        for share in small {
            self.add(Cause::Rest, share.win, share.damage);
        }
        // Stable: within a place the largest stay first.
        self.0.sort_by_key(|share| share.cause.place());
    }
}

impl Account {
    /// `None` for numbers no backend means.
    pub fn of(score: &Score) -> Option<Self> {
        let total = Points::of(score.gain())?;
        let logit = score.composite_score;
        // The score adds up in logits and is shown as games won: each cause is worth its part of
        // the shown gain. Near zero a logit is worth a quarter of a point.
        let worth = 1000.0 * if logit.abs() < 1e-3 { 0.25 } else { score.gain() / logit };

        let mut shares = Shares::default();
        shares.add(Cause::Games, score.association_mean_logit * worth, 0.0);
        for reason in &score.reasons {
            shares.add(Cause::of(reason), reason.delta_logit * worth, 0.0);
        }
        let power = score.power_score.filter(|power| power.is_finite() && !score.power_reasons.is_empty());
        if power.is_some() {
            for reason in &score.power_reasons {
                shares.add(Cause::of_power(reason), 0.0, reason.delta_power * 100.0);
            }
        }
        let (win, damage) = shares.sum();
        let unsaid = (logit * worth - win, power.map_or(0.0, |power| power * 100.0 - damage));
        shares.add(Cause::Rest, unsaid.0, unsaid.1);
        if !shares.0.iter().all(Share::makes_sense) {
            return None;
        }
        shares.fold();

        let damage_total = power.map(|power| (power * 100.0).round() as i32);
        let points = rounded(shares.0.iter().map(|share| share.win), total.tenths());
        let damages = rounded(shares.0.iter().map(|share| share.damage), damage_total.unwrap_or_default());
        let rows = shares
            .0
            .into_iter()
            .zip(points.into_iter().zip(damages))
            .map(|(share, (tenths, damage))| Row { cause: share.cause, points: Points::from_tenths(tenths), damage })
            .filter(|row| row.cause == Cause::Games || row.points != Points::default() || row.damage != 0)
            .collect();
        Some(Self { rows, total, damage: damage_total, complete: score.power_complete != Some(false) })
    }

    /// An item whose causes the backend did not send.
    pub fn of_new_item(gain: Points) -> Self {
        Self {
            rows: vec![Row { cause: Cause::NewItem, points: gain, damage: 0 }],
            total: gain,
            damage: None,
            complete: true,
        }
    }

    /// The account of a sale: what the new item adds, less what goes with the old one. The damage
    /// the old one dealt is not known, so that column has no total.
    pub fn after_selling(mut self, sold: &str, total: Points) -> Self {
        let row = Row { cause: Cause::Sold(sold.to_owned()), points: total - self.total, damage: 0 };
        self.rows.push(row);
        Self { total, damage: None, ..self }
    }

    /// The same total in few rows: the two largest causes, everything else together, and what a
    /// sale takes away.
    pub fn brief(&self) -> Vec<Row> {
        let open = |row: &&Row| !matches!(row.cause, Cause::Rest | Cause::Counted | Cause::Sold(_));
        let mut rows: Vec<Row> = self.rows.iter().filter(open).cloned().collect();
        rows.sort_by_key(|row| std::cmp::Reverse((row.points.tenths().abs(), row.damage.abs())));
        rows.truncate(2);
        rows.extend(self.rows.iter().filter(|row| matches!(row.cause, Cause::Sold(_))).cloned());
        let rest = Row {
            cause: Cause::Rest,
            points: self.total - rows.iter().fold(Points::default(), |sum, row| sum + row.points),
            damage: self.rows.iter().map(|row| row.damage).sum::<i32>()
                - rows.iter().map(|row| row.damage).sum::<i32>(),
        };
        if rest.points != Points::default() || rest.damage != 0 {
            rows.insert(rows.iter().filter(|row| !matches!(row.cause, Cause::Sold(_))).count(), rest);
        }
        rows
    }
}

/// Whole numbers next to `values` that add up to `total`, the rounded sum of them: the ones that
/// lost most by rounding down get the units still missing.
fn rounded(values: impl Iterator<Item = f64>, total: i32) -> Vec<i32> {
    let values: Vec<f64> = values.collect();
    let mut whole: Vec<i32> = values.iter().map(|value| value.floor() as i32).collect();
    let missing = total - whole.iter().sum::<i32>();
    let mut by_loss: Vec<usize> = (0..values.len()).collect();
    by_loss.sort_by(|a, b| (values[*b] - values[*b].floor()).total_cmp(&(values[*a] - values[*a].floor())));
    for index in by_loss.into_iter().take(usize::try_from(missing).unwrap_or_default()) {
        whole[index] += 1;
    }
    whole
}

/// Where each row's bar starts and how wide it is, as shares of a scale all of them fit in: each
/// goes on from where the one above ended. The total's own bar comes last.
pub fn bars(rows: &[Row], total: Points) -> Vec<(f64, f64)> {
    /// Narrower than this (in tenths), and a gain of half a point would fill the scale.
    const WIDTH: i32 = 88;
    let mut ends = Vec::with_capacity(rows.len() + 1);
    let mut sum = 0;
    for row in rows {
        ends.push((sum, sum + row.points.tenths()));
        sum += row.points.tenths();
    }
    ends.push((0, total.tenths()));
    let (mut low, mut high) =
        ends.iter().fold((0, 0), |(low, high), (from, to)| (low.min(*from).min(*to), high.max(*from).max(*to)));
    let room = (WIDTH - (high - low)).max(0);
    if high >= -low {
        high += room;
    } else {
        low -= room;
    }
    let share = |tenths: i32| (f64::from(tenths) / f64::from(high - low) * 1000.0).round() / 1000.0;
    ends.into_iter().map(|(from, to)| (share(from.min(to) - low), share((to - from).abs()))).collect()
}
