//! Read the combined activePlayer, allPlayers and events snapshot from port 2999.
//! Death in combat is transient. Only team health or elimination retires a team.
use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::{History, Phase, Player, Request, Stats};
use crate::game::{MatchError, alias_of, lenient_items};

fn id(value: &Value) -> Option<String> {
    if let Some(n) = value.as_u64() {
        return Some(n.to_string());
    }
    let s = value.as_str()?.trim().to_lowercase();
    if s.is_empty() || s.len() > 80 || matches!(s.as_str(), "order" | "chaos" | "none" | "unknown") {
        return None;
    }
    Some(s)
}

fn team(p: &Value) -> Option<String> {
    ["subteamId", "subteamID", "subTeamId", "subTeamID", "subteam", "subTeam", "teamId", "teamID", "team"]
        .iter()
        .find_map(|key| id(&p[*key]).filter(|id| !matches!(id.as_str(), "100" | "200") || key.starts_with("sub")))
}

fn count(value: &Value) -> Option<u32> {
    value.as_u64().filter(|n| *n <= 10_000).map(|n| n as u32)
}

fn same(p: &Value, name: &Value) -> bool {
    name.as_str().is_some_and(|s| {
        !s.is_empty() && ["riotId", "summonerName", "riotIdGameName"].iter().any(|field| p[*field].as_str() == Some(s))
    })
}

fn stats(raw: &Value) -> Result<Stats, MatchError> {
    let read = |key: &str| raw[key].as_f64().filter(|v| v.is_finite() && (0.0..=10_000_000.0).contains(v));
    let val = |key: &str| read(key).unwrap_or_default();
    let fraction = |value: f64| if value > 1.0 { value / 100.0 } else { value };
    let penetration = |key: &str| {
        let value = val(key);
        // Live Client can report the remaining factor (1 for no penetration).
        if (0.5..=1.0).contains(&value) { 1.0 - value } else { fraction(value).min(1.0) }
    };
    let crit = read("critDamage").filter(|v| *v > 0.0).unwrap_or(2.0);
    let haste = read("abilityHaste").unwrap_or_else(|| {
        let cdr = fraction(val("cooldownReduction")).min(0.99);
        100.0 * cdr / (1.0 - cdr)
    });
    Ok(Stats {
        max_health: read("maxHealth").filter(|v| *v > 0.0).ok_or(MatchError::Invalid)?,
        current_health: read("currentHealth"),
        armor: read("armor").ok_or(MatchError::Invalid)?,
        magic_resist: read("magicResist").ok_or(MatchError::Invalid)?,
        attack_damage: val("attackDamage"),
        ability_power: val("abilityPower"),
        attack_speed: val("attackSpeed"),
        ability_haste: haste,
        lethality: val("physicalLethality").max(val("armorPenetrationFlat")).max(val("lethality")),
        armor_pen_pct: penetration("armorPenetrationPercent"),
        magic_pen_flat: val("magicPenetrationFlat").max(val("magicLethality")),
        magic_pen_pct: penetration("magicPenetrationPercent"),
        crit_chance: fraction(val("critChance")),
        crit_damage: if crit > 10.0 { crit / 100.0 } else { crit },
    })
}

fn participant(p: &Value, active: Option<&Value>, events: &[&Value]) -> Player {
    let score = |key: &str| p["scores"][key].as_u64().filter(|v| *v <= 10000);
    let champion = p["rawChampionName"]
        .as_str()
        .and_then(alias_of)
        .or_else(|| p["championName"].as_str().map(|s| s.to_lowercase().replace([' ', '.', '\''], "")))
        .filter(|s| !s.is_empty() && s.len() <= 80)
        .unwrap_or_else(|| "unknown".into());
    let level = active.and_then(|a| a["level"].as_u64()).or_else(|| p["level"].as_u64()).unwrap_or(1).clamp(1, 100);
    let kills = || events.iter().filter(|e| e["EventName"] == "ChampionKill");
    Player {
        champion,
        team: team(p),
        level,
        items: lenient_items(p).into_iter().take(16).collect(),
        augments: BTreeMap::new(),
        kills: score("kills").unwrap_or_else(|| kills().filter(|e| same(p, &e["KillerName"])).count() as u64),
        deaths: score("deaths").unwrap_or_else(|| kills().filter(|e| same(p, &e["VictimName"])).count() as u64),
        assists: score("assists").unwrap_or_else(|| {
            kills().filter(|e| e["Assisters"].as_array().is_some_and(|names| names.iter().any(|n| same(p, n)))).count()
                as u64
        }),
    }
}

pub(crate) fn parse(data: &Value, active_index: usize, gold: f64) -> Result<Request, MatchError> {
    let all = data["allPlayers"].as_array().filter(|v| v.len() <= 64).ok_or(MatchError::Invalid)?;
    let me = all.get(active_index).ok_or(MatchError::Invalid)?;
    let active = &data["activePlayer"];
    let game = &data["gameData"];
    let mut ids = BTreeSet::new();
    let events: Vec<_> = data["events"]["Events"]
        .as_array()
        .into_iter()
        .flatten()
        .take(10_000)
        .filter(|e| e["EventID"].as_u64().is_none_or(|id| ids.insert(id)))
        .collect();
    let players: Vec<_> =
        all.iter().enumerate().map(|(i, p)| participant(p, (i == active_index).then_some(active), &events)).collect();
    let mut team_health = BTreeMap::new();
    let mut phase = Phase::Unknown;
    let mut round = 0;
    let mut history = History::default();
    for event in events {
        let Some(name) = event["EventName"].as_str() else { continue };
        match name {
            "RoundStart" | "RoundStarted" | "ArenaRoundStart" | "CombatStart" => {
                round = count(&event["Round"]).unwrap_or(round + u32::from(name != "CombatStart"));
                phase = Phase::Combat;
            }
            "RoundEnd" | "RoundEnded" | "ArenaRoundEnd" | "PreparationStart" | "ShoppingStart" => {
                round = count(&event["Round"]).unwrap_or(round);
                phase = Phase::Preparation;
            }
            "TeamEliminated" | "TeamHealthUpdate" => {
                if let Some(key) = id(&event["TeamID"]).or_else(|| team(event)) {
                    if name == "TeamEliminated" {
                        team_health.insert(key, 0);
                    } else if let Some(hp) = count(&event["TeamHealth"])
                        && team_health.get(&key) != Some(&0)
                    {
                        team_health.insert(key, hp);
                    }
                }
            }
            "ItemPurchased" if same(me, &event["PlayerName"]) || same(me, &event["SummonerName"]) => {
                if let Some(number) = event["ItemID"].as_u64().and_then(|v| u32::try_from(v).ok()) {
                    match number {
                        220000 => history.purchased_anvils += 1,
                        220001..=220007 => history.shop_purchase = true,
                        _ if number > 0
                            && history.seen_items.len() < super::MAX_SEEN_ITEMS
                            && !history.seen_items.contains(&number) =>
                        {
                            history.seen_items.push(number);
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    for (p, row) in players.iter().zip(all) {
        if let (Some(key), Some(hp)) = (&p.team, count(&row["teamHealth"]))
            && team_health.get(key) != Some(&0)
        {
            team_health.insert(key.clone(), hp);
        }
    }
    match game["phase"].as_str().map(str::to_ascii_lowercase).as_deref() {
        Some("preparation" | "shopping" | "buy") => phase = Phase::Preparation,
        Some("combat" | "fight") => phase = Phase::Combat,
        _ => {}
    }
    Ok(Request {
        players,
        active_index,
        stats: stats(&active["championStats"])?,
        gold,
        phase,
        round: count(&game["round"]).unwrap_or(round),
        next_team: None,
        team_health,
        history,
        augments: BTreeMap::new(),
        offer: None,
        removal: false,
        rerolls: count(&active["rerolls"]),
        locale: "en_us",
    })
}
