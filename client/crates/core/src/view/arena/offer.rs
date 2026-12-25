//! The cards of an anvil or an augment round.

use super::{
    super::{
        DesignRect,
        gold::whole,
        offer::{BadgeView, Notice, OfferView, Rank, Table, TableRow, asked},
    },
    Arena,
    shard::{Figure, SEEN},
};
use crate::{
    arena::{Action, Choice, Kind},
    i18n::Sign,
    why::Tone,
};

/// Below this gap between the two best estimates the first place is a tie.
const TIE_POINTS: f64 = 0.5;
/// A shard is worth much less than a point: two are a tie when the second gives this much of the first.
const TIE_SHARE: f64 = 0.9;
/// Rerolling the cards that lose is worth a line from this gain on.
const REROLL_POINTS: f64 = 1.0;
/// A card picked this often that trails its peers this much is a popular trap.
const TRAP_GAMES: u32 = 1000;
const TRAP_POINTS: f64 = -2.0;

fn is_trap(choice: &Choice) -> bool {
    choice.action != Action::Remove
        && choice.basis.as_deref() == Some("empirical")
        && choice.observed.is_some_and(|observed| observed <= TRAP_POINTS)
        && choice.games >= TRAP_GAMES
}

impl Arena<'_> {
    fn tie(&self) -> bool {
        let decision = &self.data.decision;
        let [first, second, ..] = &decision.ranked[..] else { return false };
        if decision.kind == Some(Kind::Stat) {
            second.score >= TIE_SHARE * first.score
        } else {
            first.score - second.score < TIE_POINTS
        }
    }

    fn figure(&self, choice: &Choice) -> Figure {
        if matches!(choice.action, Action::Shard | Action::Shardholder) {
            return self.shard_figure(choice);
        }
        let (value, tone) = self.value(choice);
        Figure { value, unit: String::new(), tone }
    }

    pub(super) fn badges(&self, cards: &[Option<DesignRect>]) -> Vec<BadgeView> {
        let decision = &self.data.decision;
        let at = |index: usize| cards.get(index).copied().flatten();
        let tie = self.tie();
        let mut badges: Vec<BadgeView> = decision
            .ranked
            .iter()
            .enumerate()
            .filter_map(|(index, choice)| {
                let card = at(choice.index?)?;
                let rank = Rank {
                    place: index + 1,
                    first: if choice.action == Action::Remove { "arena.give_up" } else { "offer.rank.1" },
                    trap: is_trap(choice),
                    tie: tie && index < 2,
                    poor: decision.reroll.then_some("offer.reroll"),
                    partial: !decision.unreadable.is_empty(),
                    outdated: self.around.outdated,
                };
                let (tag, tag_tone) = rank.tag(self.pen);
                let Figure { value, unit, tone } = self.figure(choice);
                Some(BadgeView {
                    card,
                    id: choice.id.clone(),
                    best: rank.best(),
                    tag,
                    tag_tone,
                    piece: None,
                    line: self.line(choice),
                    extra: String::new(),
                    value,
                    unit,
                    tone,
                })
            })
            .collect();
        if self.around.given_up {
            let missed = (0..cards.len()).filter(|index| decision.unread(*index));
            badges.extend(missed.filter_map(|index| Some(asked(at(index)?, "offer.unread", self.pen))));
        }
        badges.sort_by(|a, b| a.card.left.total_cmp(&b.card.left));
        badges
    }

    /// What taking the card does, or giving it up, in the one line there is room for.
    fn line(&self, choice: &Choice) -> String {
        let level = choice.level.unwrap_or(1).to_string();
        match choice.action {
            Action::Upgrade => self.pen.l.tf("arena.upgrade", &[("level", &level)]),
            Action::Shard => self.shard_line(choice),
            Action::Remove => self.loss(choice),
            Action::New | Action::Shardholder | Action::Buy | Action::Item | Action::Swap => self.reason(choice),
        }
    }

    /// The most that goes away with an augment: damage or health.
    fn loss(&self, choice: &Choice) -> String {
        let (key, change) = if choice.ehp_pct < choice.damage_pct {
            ("arena.loses_health", choice.ehp_pct)
        } else {
            ("arena.loses_damage", choice.damage_pct)
        };
        if change > -SEEN {
            return self.reason(choice);
        }
        self.pen.l.tf(key, &[("share", &format!("{}%", self.pen.l.number(-change, 0, Sign::Negative)))])
    }

    pub(super) fn offer(&self, cards: &[Option<DesignRect>]) -> OfferView {
        let l = self.pen.l;
        let decision = &self.data.decision;
        let there = |choice: &&Choice| choice.index.is_none_or(|at| cards.get(at).is_some_and(Option::is_some));
        let mut choices: Vec<&Choice> = decision.ranked.iter().filter(there).collect();
        let why = choices.iter().map(|choice| self.why(choice)).collect();
        choices.sort_by_key(|choice| choice.index);
        let shards = decision.kind == Some(Kind::Stat);
        let metric = |value: f64| format!("{}%", l.number(value, 0, Sign::Always));
        let values = |choice: &Choice| {
            let (first, rest) = if shards {
                (None, self.shard_cells(choice))
            } else {
                (Some(self.value(choice)), [metric(choice.damage_pct), metric(choice.ehp_pct)])
            };
            first.into_iter().chain(rest.map(|text| (text, Tone::Muted))).collect()
        };
        let rows: Vec<TableRow> = choices
            .into_iter()
            .map(|choice| TableRow {
                id: choice.id.clone(),
                name: self.piece(choice).name,
                detail: if shards {
                    self.shard_text(choice)
                } else if choice.games > 0 {
                    l.tf("arena.count", &[("games", &whole(l, choice.games))])
                } else {
                    l.t("arena.no_games").to_owned()
                },
                spread: None,
                values: values(choice),
            })
            .collect();
        let columns = &["arena.top4_column", "arena.damage_column", "arena.health_column"][usize::from(shards)..];
        OfferView {
            notice: self.notice(),
            effects: Vec::new(),
            table: (!rows.is_empty()).then(|| Table {
                columns: columns.iter().map(|key| l.t(key).to_owned()).collect(),
                zero: None,
                rows,
            }),
            why,
            held: self.held(),
        }
    }

    fn notice(&self) -> Option<Notice> {
        let l = self.pen.l;
        let decision = &self.data.decision;
        let say = |title: &str, text: String| Some(Notice { title: l.t(title).to_owned(), text });
        if decision.kind == Some(Kind::Unreadable) {
            return say("arena.unreadable", l.t("arena.unreadable_text").to_owned());
        }
        let Some(best) = decision.ranked.first() else {
            return say("arena.no_choice", l.t("arena.no_choice_text").to_owned());
        };
        if best.action == Action::Remove {
            return say("arena.removal", l.t("arena.removal_text").to_owned());
        }
        let points = |value: f64| l.number(value, 1, Sign::Negative);
        if decision.reroll {
            let text = match decision.reroll_bar {
                Some(bar) => l.tf("arena.reroll_gap", &[("gap", &points(bar - best.score))]),
                None => l.t("arena.reroll_text").to_owned(),
            };
            return say("arena.reroll", text);
        }
        let others = decision.reroll_others.filter(|gain| *gain >= REROLL_POINTS && decision.unreadable.is_empty())?;
        say("arena.reroll_others", l.tf("arena.reroll_others_text", &[("gain", &points(others))]))
    }
}
