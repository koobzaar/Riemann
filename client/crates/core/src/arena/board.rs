//! Who holds which augment, from the scoreboard (Tab). It is the only place that shows what
//! was swapped away and what the opponents picked: the Live Client API has no augments.
use std::{collections::BTreeMap, sync::LazyLock};

use riemann_vision::{
    Frame, FrameColor, Gray,
    board::{Board, Icon, Row, Slot, inspect},
    ocr_input, small_text,
};

use super::{Request, hud::Knowledge};
use crate::{api::LiveMapping, source::TitleReader};

/// Every augment icon, and the augments drawn with it.
static ICONS: LazyLock<(Vec<Icon>, Vec<Vec<String>>)> = LazyLock::new(|| {
    let entries: Vec<(Vec<String>, String, Vec<i8>)> =
        serde_json::from_str(include_str!("board.json")).expect("embedded augment icons are valid JSON");
    entries
        .into_iter()
        .map(|(ids, color, cells)| {
            let color = match color.as_str() {
                "silver" => FrameColor::Silver,
                "gold" => FrameColor::Gold,
                _ => FrameColor::Prismatic,
            };
            (Icon { color, cells }, ids)
        })
        .unzip()
});

pub fn observe(frame: &Frame<'_>, cursor: Option<(i32, i32)>) -> Option<Board> {
    inspect(frame, &ICONS.0, cursor)
}

/// One held augment: several ids while only its icon is known and others share it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    pub ids: Vec<String>,
    pub level: u8,
}

impl Held {
    pub fn only(&self) -> Option<&String> {
        if let [id] = self.ids.as_slice() { Some(id) } else { None }
    }
}

impl Knowledge {
    /// Takes each readable row as that player's augments, in place of what was known.
    pub fn read_board(
        &mut self,
        board: &Board,
        request: &mut Request,
        reader: &dyn TitleReader,
        catalog: &LiveMapping,
    ) {
        for (index, row) in board.rows.iter().enumerate() {
            let Some(player) = who(row, request, reader, catalog) else { continue };
            let champion = request.players[player].champion.clone();
            let mine = player == request.active_index;
            // What an earlier tooltip or the player's own pick settled still tells icons apart.
            let mut known: Vec<String> =
                self.held.get(&champion).into_iter().flatten().filter_map(|h| h.only().cloned()).collect();
            if mine {
                known.extend(request.augments.keys().cloned());
            }
            let mut held: Vec<Held> = Vec::new();
            let mut unread = false;
            for (slot, seen) in row.slots.iter().enumerate() {
                let tooltip = board.hovered.as_ref().filter(|(r, s, _)| (*r, *s) == (index, slot));
                let name = tooltip.and_then(|(_, _, title)| reader.read(&ocr_input(title)).ok());
                match seen {
                    Slot::Empty => {}
                    Slot::Unread => {
                        // An icon newer than the references: its tooltip still names it.
                        match name.and_then(|name| catalog.augment_named(&name).ok()) {
                            Some(id) => held.push(Held { ids: vec![id], level: 1 }),
                            None => unread = true,
                        }
                    }
                    Slot::Seen { icons, stars } => {
                        let mut ids: Vec<String> = icons
                            .iter()
                            .flat_map(|icon| &ICONS.1[*icon])
                            .filter(|id| fits(catalog, id, *stars))
                            .cloned()
                            .collect();
                        if let Some(name) = name {
                            ids = closest(&name, ids, catalog);
                        }
                        if ids.is_empty() {
                            unread = true;
                        } else {
                            held.push(Held { ids, level: stars.unwrap_or(1) });
                        }
                    }
                }
            }
            settle(&mut held, &known);
            if mine {
                let mut augments: BTreeMap<String, u8> =
                    held.iter().filter_map(|h| Some((h.only()?.clone(), h.level))).collect();
                if unread {
                    // One of them may be the slot that could not be read.
                    for (id, level) in &request.augments {
                        if augments.len() < super::MAX_AUGMENTS && !held.iter().any(|h| h.ids.contains(id)) {
                            augments.insert(id.clone(), *level);
                        }
                    }
                }
                request.augments = augments;
            }
            self.held.insert(champion, held);
        }
        self.assign(request);
    }
}

/// Stars say the level, and an augment without levels has none.
fn fits(catalog: &LiveMapping, id: &str, stars: Option<u8>) -> bool {
    let Some(most) = catalog.augment_levels.get(id).copied() else { return false };
    stars.map_or(most == 1, |stars| most > 1 && stars <= most)
}

/// Nobody holds an augment twice: each one settled leaves the others' choices.
fn settle(held: &mut [Held], known: &[String]) {
    for id in known {
        let taken = held.iter().any(|h| h.only() == Some(id));
        if !taken && let Some(one) = held.iter_mut().find(|h| h.ids.len() > 1 && h.ids.contains(id)) {
            one.ids = vec![id.clone()];
        }
    }
    for _ in 0..held.len() {
        let settled: Vec<String> = held.iter().filter_map(|h| h.only().cloned()).collect();
        for one in held.iter_mut().filter(|h| h.ids.len() > 1) {
            let left: Vec<String> = one.ids.iter().filter(|id| !settled.contains(id)).cloned().collect();
            if !left.is_empty() {
                one.ids = left;
            }
        }
    }
}

/// The candidates whose name is nearest to the one read; all of them when none is near.
fn closest(read: &str, ids: Vec<String>, catalog: &LiveMapping) -> Vec<String> {
    let distance = |id: &String| {
        let names = catalog.augment_names.get(id)?;
        names.values().map(|name| distance(read, name)).min()
    };
    let Some(best) = ids.iter().filter_map(distance).min().filter(|best| *best * 4 <= letters(read).len()) else {
        return ids;
    };
    ids.into_iter().filter(|id| distance(id) == Some(best)).collect()
}

/// The champion's name prepared for the reader in several ways: it skips some short words
/// alone on a line, and which ones depends on their size and weight.
pub fn champion_inputs(row: &Row) -> impl Iterator<Item = Gray> {
    [(70, 3), (90, 2), (70, 2), (80, 5)]
        .into_iter()
        .map(|(threshold, scale)| small_text(&row.champion, threshold, scale))
}

/// The player of a row: the champion of this match with the name written there.
fn who(row: &Row, request: &Request, reader: &dyn TitleReader, catalog: &LiveMapping) -> Option<usize> {
    // The least edits to a champion's name, and the one player that has it.
    let mut best: Option<(usize, Option<usize>)> = None;
    for read in champion_inputs(row).filter_map(|image| reader.read(&image).ok()) {
        for (index, player) in request.players.iter().enumerate() {
            let name = catalog.champion_names.get(&player.champion).unwrap_or(&player.champion);
            let edits = distance(&read, name).min(distance(&read, &player.champion));
            if edits * 3 > letters(&read).len() {
                continue;
            }
            best = match best {
                Some((least, _)) if edits > least => best,
                Some((least, one)) if edits == least => Some((least, one.filter(|one| *one == index))),
                _ => Some((edits, Some(index))),
            };
        }
        if best.is_some_and(|(edits, _)| edits == 0) {
            break;
        }
    }
    best.and_then(|(_, one)| one).or_else(|| row.own.then_some(request.active_index))
}

fn letters(text: &str) -> Vec<char> {
    text.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// Edits between two names, letters only.
fn distance(a: &str, b: &str) -> usize {
    let (a, b) = (letters(a), letters(b));
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut corner = std::mem::replace(&mut row[0], i + 1);
        for (j, y) in b.iter().enumerate() {
            let edit = (corner + usize::from(x != y)).min(row[j] + 1).min(row[j + 1] + 1);
            corner = std::mem::replace(&mut row[j + 1], edit);
        }
    }
    row[b.len()]
}

/// The augments drawn with an icon of `Slot::Seen`.
pub fn names(icon: usize) -> &'static [String] {
    &ICONS.1[icon]
}
