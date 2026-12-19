//! Join scoreboard emblems to Live Client teams using visible champion portraits.
//! Scoreboard rank and player order are never used as team identifiers.
use std::{collections::BTreeMap, sync::LazyLock};

use riemann_vision::{
    Frame, Rect, Title,
    hud::{digits, identify, rows},
    small_text,
};

use super::{Phase, Request};
use crate::source::TitleReader;

type Templates = Vec<(&'static str, &'static [i8])>;
static ICONS: LazyLock<BTreeMap<String, Vec<i8>>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("icons.json")).expect("embedded Arena signatures are valid JSON")
});
static TEAMS: LazyLock<Templates> = LazyLock::new(|| group(|s| s.starts_with("team")));
static STAGES: LazyLock<Templates> = LazyLock::new(|| group(|s| s.ends_with("current")));
static PORTRAITS: LazyLock<Templates> = LazyLock::new(|| group(|s| !s.starts_with("team") && !s.ends_with("current")));

fn group(keep: impl Fn(&str) -> bool) -> Templates {
    ICONS.iter().filter(|(k, _)| keep(k)).map(|(k, v)| (k.as_str(), v.as_slice())).collect()
}

#[derive(Debug, Clone, PartialEq)]
pub struct Hud {
    pub phase: Phase,
    pub round: Option<Title>,
    pub teams: Vec<Row>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub emblem: &'static str,
    pub health: Option<Title>,
    pub eliminated: bool,
    pub next: bool,
    pub champions: Vec<&'static str>,
}

fn mascot(name: &str) -> &str {
    match name.trim_start_matches("team").trim_end_matches("eliminated") {
        "wolves" => "wolf",
        other => other.trim_end_matches('s'),
    }
}

pub fn observe(top: &Frame<'_>, side: &Frame<'_>) -> Hud {
    // Coordinates measured on arena_prismatic_anvil.png, in the 640 × 360 reference.
    let phase = match identify(top, (320.0, 12.67), 11.33, &STAGES) {
        Some("combatcurrent") => Phase::Combat,
        Some(_) => Phase::Preparation,
        None => Phase::Unknown,
    };
    let round = digits(top, Rect::new(307, 1, 334, 8));
    let mut teams = Vec::new();
    for (key, y) in rows(side, &TEAMS) {
        let center = y.round() as i32;
        let health = digits(side, Rect::new(602, center - 4, 615, center + 4));
        let next = identify(side, (611.0, y + 10.0), 7.0, &STAGES) == Some("combatcurrent");
        let mut champions = Vec::new();
        let mut x = 1780.0;
        while x > f64::from(riemann_vision::hud::SIDE.left) * 3.0 + 18.0
            && riemann_vision::hud::portrait_ring(side, x / 3.0, y)
        {
            let Some(champ) = identify(side, (x / 3.0, y), 10.67, &PORTRAITS) else {
                break;
            };
            champions.push(champ);
            x -= 40.0;
        }
        teams.push(Row { emblem: mascot(key), health, eliminated: key.ends_with("eliminated"), next, champions });
    }
    Hud { phase, round, teams }
}

fn number(reader: &dyn TitleReader, title: Option<&Title>) -> Option<u32> {
    let text = reader.read(&small_text(title?, 125, 3)).ok()?;
    text.split_whitespace().last()?.parse().ok().filter(|v| *v <= 1000)
}

#[derive(Default, Debug, Clone, PartialEq)]
pub(crate) struct Knowledge {
    pub emblems: BTreeMap<String, String>,
    pub members: BTreeMap<String, String>,
    /// Each champion's augments, as last seen on the scoreboard.
    pub held: BTreeMap<String, Vec<super::board::Held>>,
}

impl Knowledge {
    pub fn assign(&self, request: &mut Request) {
        let me = request.players[request.active_index].champion.clone();
        for player in &mut request.players {
            if player.champion != me
                && let Some(held) = self.held.get(&player.champion)
            {
                player.augments = held.iter().filter_map(|h| Some((h.only()?.clone(), h.level))).collect();
            }
            if player.team.is_none() {
                player.team = self.members.get(&player.champion).cloned();
            }
        }
    }

    pub fn read(&mut self, hud: &Hud, request: &mut Request, reader: &dyn TitleReader) {
        if hud.phase != Phase::Unknown {
            if request.phase == Phase::Combat && hud.phase == Phase::Preparation {
                request.next_team = None;
            }
            request.phase = hud.phase;
        }
        if let Some(round) = number(reader, hud.round.as_ref()).filter(|&r| r > 0 && r <= 100) {
            if round > request.round {
                request.next_team = None;
            }
            request.round = request.round.max(round);
        }
        let titles: Vec<_> = hud.teams.iter().filter_map(|row| row.health.as_ref()).collect();
        let scores = riemann_vision::score_input(&titles)
            .and_then(|image| reader.read(&image).ok())
            .map(|line| {
                line.split_whitespace().map(|s| s.parse::<u32>().ok().filter(|n| *n <= 1000)).collect::<Vec<_>>()
            })
            .filter(|values| values.len() == titles.len())
            .unwrap_or_default();
        let mut scores = scores.into_iter();
        let mut candidates = Vec::new();
        for row in &hud.teams {
            let read = row.health.as_ref().and_then(|_| scores.next().flatten());
            let players: Vec<_> = row
                .champions
                .iter()
                .filter_map(|&alias| {
                    let mut matching = request.players.iter().filter(|p| p.champion == alias);
                    let found = matching.next()?;
                    matching.next().is_none().then_some(found)
                })
                .collect();
            let known: Vec<_> = players.iter().filter_map(|p| p.team.as_ref()).collect();
            if known.windows(2).any(|pair| pair[0] != pair[1]) {
                continue;
            }
            let key = known
                .first()
                .map(|v| (*v).clone())
                .or_else(|| self.emblems.get(row.emblem).cloned())
                .unwrap_or_else(|| row.emblem.to_owned());
            if let Some(prev) = self.emblems.get(row.emblem)
                && prev != &key
            {
                continue;
            }
            // A collapsed row carries no evidence about its player ids. Join the
            // emblem only after it expands, even if that happens several rounds later.
            if !players.is_empty() {
                self.emblems.insert(row.emblem.to_owned(), key.clone());
                if key != row.emblem
                    && let Some(hp) = request.team_health.remove(row.emblem)
                {
                    request.team_health.entry(key.clone()).or_insert(hp);
                }
            }
            for player in players {
                self.members.insert(player.champion.clone(), key.clone());
            }
            let hp = if row.eliminated { Some(0) } else { read };
            if let Some(value) = hp
                && request.team_health.get(&key) != Some(&0)
            {
                request.team_health.insert(key.clone(), value);
            }
            if row.next && request.team_health.get(&key) != Some(&0) {
                candidates.push(key);
            }
        }
        self.assign(request);
        if request.next_team.as_ref().is_some_and(|key| request.team_health.get(key) == Some(&0))
            || !candidates.is_empty()
        {
            request.next_team = None;
        }
        if let [next] = candidates.as_slice()
            && request.players.iter().any(|p| p.team.as_ref() == Some(next))
            && request.players[request.active_index].team.as_ref() != Some(next)
        {
            request.next_team = Some(next.clone());
        }
    }
}
