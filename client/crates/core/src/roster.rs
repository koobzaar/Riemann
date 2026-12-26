//! Who each player is. The game reports the character on screen, which a form (Mega Gnar), a
//! disguise (Neeko), a possession (Viego) or a spell (Lulu's Polymorph) changes for a while.

use std::{
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
};

use serde_json::{Value, json};

use crate::{
    api::LiveMapping,
    game::{alias_shown, lenient_items, own_row, raw_name},
};

/// More than any mode seats.
const MAX_PLAYERS: usize = 64;
/// A possession is over by then: it lasts 10 s (Viego's `TransformDuration`), and a spell being
/// cast holds it a little longer.
const POSSESSION_S: f64 = 15.0;

#[derive(Debug, Default)]
pub(crate) struct Roster {
    /// By a hash of the player's name, which is not kept.
    seats: HashMap<u64, Seat>,
    /// The active player's own `championStats`.
    stats: Value,
}

#[derive(Debug, Default)]
struct Seat {
    alias: String,
    /// What the game calls the champion; null until it is seen.
    name: Value,
    items: Vec<u32>,
    /// The character shown last.
    shown: String,
    /// When, on the game's clock, that character brought other items: they are not the player's,
    /// and neither are the stats.
    lent_at: Option<f64>,
}

impl Roster {
    /// Puts each player's own champion, items and stats back in the reading of the match at `clock`.
    /// `played`: the active player's champion, if it is known from before the app was opened.
    pub(crate) fn restore(
        &mut self,
        data: &mut Value,
        clock: f64,
        catalog: Option<&LiveMapping>,
        played: Option<&str>,
    ) {
        let me = own_row(data);
        let Some(rows) = data.get_mut("allPlayers").and_then(Value::as_array_mut) else { return };
        let keys = keys(rows);
        // Everyone is seated before anyone is told apart: a copy is known by who it copies.
        for (index, (row, key)) in rows.iter().zip(&keys).enumerate() {
            if let (Some(key), Some(shown)) = (key, alias_shown(row))
                && self.seats.len() < MAX_PLAYERS
            {
                let played = played.filter(|_| me == Some(index));
                self.seats.entry(*key).or_insert_with(|| Seat {
                    alias: played.map_or_else(|| shown.clone(), str::to_owned),
                    shown,
                    ..Seat::default()
                });
            }
        }
        for (row, key) in rows.iter_mut().zip(&keys) {
            let Some(key) = key else { continue };
            let shown = alias_shown(row);
            let copied = self.seats.iter().any(|(other, seat)| other != key && shown.as_ref() == Some(&seat.alias));
            let Some(seat) = self.seats.get_mut(key) else { continue };
            seat.see(row, shown, clock, copied, catalog);
            seat.write(row);
        }
        let mine = me.and_then(|me| keys[me]).and_then(|key| self.seats.get(&key));
        if let (Some(mine), Some(stats)) = (mine, data.pointer_mut("/activePlayer/championStats")) {
            if mine.lent_at.is_some() { stats.clone_from(&self.stats) } else { self.stats.clone_from(stats) }
        }
    }
}

impl Seat {
    /// `copied`: what is shown is the champion of another player.
    fn see(&mut self, row: &Value, shown: Option<String>, clock: f64, copied: bool, catalog: Option<&LiveMapping>) {
        let items = lenient_items(row);
        if let Some(shown) = shown {
            let known = |alias: &str| catalog.is_some_and(|catalog| catalog.champions.contains_key(alias));
            // The first reading came during a change if it showed no champion, or if the player is
            // shown later as one that nobody else plays.
            let revealed = known(&shown) && (!copied || !known(&self.alias));
            if shown == self.alias || revealed {
                self.alias.clone_from(&shown);
                self.name = row["championName"].clone();
                self.lent_at = None;
            } else if shown != self.shown {
                // A possession comes with the victim's items; a form or a disguise keeps the player's.
                self.lent_at = (items != self.items).then_some(clock);
            }
            self.shown = shown;
        }
        // Other items that outlast a possession were bought as a disguise began.
        self.lent_at = self.lent_at.filter(|since| clock - since <= POSSESSION_S);
        if self.lent_at.is_none() {
            self.items = items;
        }
    }

    fn write(&self, row: &mut Value) {
        let Some(row) = row.as_object_mut() else { return };
        row.insert("rawChampionName".into(), raw_name(&self.alias).into());
        row.insert("championName".into(), self.name.clone());
        if self.lent_at.is_some() {
            let items = self.items.iter().enumerate().map(|(slot, id)| json!({ "slot": slot, "itemID": id }));
            row.insert("items".into(), items.collect());
        }
    }
}

/// What tells each player apart: nothing when they have no name, or another player's.
fn keys(rows: &[Value]) -> Vec<Option<u64>> {
    let keys: Vec<Option<u64>> = rows.iter().map(key).collect();
    let alone = |key: &u64| keys.iter().flatten().filter(|other| *other == key).count() == 1;
    keys.iter().map(|key| key.filter(alone)).collect()
}

fn key(row: &Value) -> Option<u64> {
    let named = |field: &str| row.get(field).and_then(Value::as_str).filter(|name| !name.is_empty());
    let name = named("riotId").or_else(|| named("summonerName"))?;
    let mut hasher = DefaultHasher::new();
    name.hash(&mut hasher);
    Some(hasher.finish())
}
