//! What a stat shard gives, in the numbers that the player sees on the screen.

use super::{
    super::{
        panel::{Rival, Rivals},
        why::Fact,
    },
    Arena,
};
use crate::{
    arena::{Change, Choice},
    i18n::Sign,
    why::Tone,
};

const SHARES: [&str; 4] = ["crit_chance", "crit_damage", "armor_pen_pct", "magic_pen_pct"];
/// Percents under this are shown as none.
pub(super) const SEEN: f64 = 0.5;
const LISTED: usize = 4;

/// The big number of a card and what it counts.
pub(super) struct Figure {
    pub value: String,
    pub unit: String,
    pub tone: Tone,
}

impl Arena<'_> {
    /// Its gold, or the damage or health it adds, whichever is more: a shard is worth a fraction of a point of top 4.
    pub(super) fn shard_figure(&self, choice: &Choice) -> Figure {
        let l = self.pen.l;
        if let Some(gold) = choice.gold {
            let value = l.number(gold, 0, Sign::Negative);
            return Figure { value, unit: l.t("arena.shard.gold").to_owned(), tone: Tone::Up };
        }
        if !measured(choice) {
            return Figure { value: String::new(), unit: String::new(), tone: Tone::Zero };
        }
        let (unit, most) = if choice.ehp_pct > choice.damage_pct {
            ("arena.health_column", choice.ehp_pct)
        } else {
            ("arena.damage_column", choice.damage_pct)
        };
        Figure {
            value: format!("{}%", l.number(most, 0, Sign::Always)),
            unit: l.t(unit).to_owned(),
            tone: if most < SEEN { Tone::Muted } else { Tone::Up },
        }
    }

    /// `Velocidade de ataque 1,66 → 1,90`
    pub(super) fn shard_line(&self, choice: &Choice) -> String {
        let l = self.pen.l;
        if choice.gold.is_some() {
            return l.t("arena.shard.until_the_end").to_owned();
        }
        let changes: Vec<String> = self
            .changes(choice)
            .into_iter()
            .map(|(stat, numbers)| l.tf("arena.shard.stat", &[("stat", stat), ("numbers", &numbers)]))
            .collect();
        if !changes.is_empty() {
            changes.join(l.t("text.comma"))
        } else if choice.reason == "anvil" && measured(choice) {
            l.t("arena.shard.random").to_owned()
        } else {
            self.reason(choice)
        }
    }

    /// The same for where no big number stands beside it.
    pub(super) fn shard_text(&self, choice: &Choice) -> String {
        let l = self.pen.l;
        let gold = choice.gold.map(|gold| l.number(gold, 0, Sign::Negative));
        gold.map_or_else(|| self.shard_line(choice), |gold| l.tf("arena.shard.brings", &[("gold", &gold)]))
    }

    /// The cells of a shard beside the other cards: damage and health.
    pub(super) fn shard_cells(&self, choice: &Choice) -> [String; 2] {
        [choice.damage_pct, choice.ehp_pct].map(|value| {
            if measured(choice) { format!("{}%", self.pen.l.number(value, 0, Sign::Always)) } else { "—".to_owned() }
        })
    }

    pub(super) fn shard_facts(&self, choice: &Choice) -> Vec<Fact> {
        let fact = |(stat, value): (&str, String)| Fact { label: stat.to_owned(), value, tone: Tone::Plain };
        self.changes(choice).into_iter().map(fact).collect()
    }

    /// The shards to hope for, while anvils are what is left to buy.
    pub(super) fn hoped(&self) -> impl Iterator<Item = &Choice> {
        self.data.decision.shards.iter().take(LISTED)
    }

    pub(super) fn shards(&self) -> Option<Rivals> {
        let row = |choice: &Choice| {
            let Figure { value, unit, tone } = self.shard_figure(choice);
            Rival {
                piece: self.piece(choice),
                coin: None,
                detail: self.shard_line(choice),
                value,
                unit,
                tone,
                spread: None,
            }
        };
        let rows: Vec<Rival> = self.hoped().map(row).collect();
        (!rows.is_empty()).then(|| Rivals {
            title: self.pen.l.t("arena.shards").to_owned(),
            axis: None,
            rows,
            pickable: false,
        })
    }

    /// The name of each stat that changes, and its numbers.
    fn changes<'c>(&'c self, choice: &'c Choice) -> Vec<(&'static str, String)> {
        let named =
            |change: &Change| Some((self.pen.l.lookup(&format!("stat.{}", change.stat))?, self.numbers(change)));
        choice.changes.iter().filter_map(named).collect()
    }

    fn numbers(&self, change: &Change) -> String {
        let l = self.pen.l;
        let amount = |value: f64| match change.stat.as_str() {
            "attack_speed" => l.number(value, 2, Sign::Negative),
            stat if SHARES.contains(&stat) => self.pen.percent(value),
            _ => l.number(value, 0, Sign::Negative),
        };
        let (before, after) = (amount(change.before), amount(change.after));
        match change.limit.filter(|limit| change.after >= *limit) {
            Some(limit) if change.before >= limit => l.tf("arena.shard.at_limit", &[("limit", &amount(limit))]),
            Some(limit) => l.tf("arena.shard.to_limit", &[("before", &before), ("limit", &amount(limit))]),
            None => l.tf("arena.shard.change", &[("before", &before), ("after", &after)]),
        }
    }
}

/// Whether damage and health say what the shard gives: they say nothing of movement, tenacity or gold.
fn measured(choice: &Choice) -> bool {
    !choice.changes.is_empty() || choice.damage_pct.max(choice.ehp_pct) >= SEEN
}
