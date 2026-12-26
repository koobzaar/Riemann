//! The live match as the Riot Live Client Data API reports it (`/liveclientdata/allgamedata`).

use std::collections::BTreeMap;

use serde_json::Value;

use crate::api::{BasicAttackStats, GameMode, LiveMapping, Player, PlayerStats, readable_id};

/// `RecommendItemsRequest.enemies` / `.allies` / `EnemyPlayer.item_ids` limits.
pub const MAX_ENEMIES: usize = 5;
pub const MAX_ALLIES: usize = 4;
pub const MAX_PLAYER_ITEMS: usize = 10;

const ALIAS_PREFIX: &str = "game_character_displayname_";

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum MatchError {
    #[error("unsupported mode or map")]
    UnsupportedMode,
    #[error("match ended")]
    Ended,
    #[error("invalid Live Client Data response")]
    Invalid,
    #[error("inventory or champion missing from the synced catalog")]
    CatalogMissing,
}

/// How the source reports `critChance`. The live game's unit is unverified, so live
/// reads pass `None` and send no observed crit (fixtures use percent).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CritUnit {
    Percent,
    Fraction,
}

/// Another player: champion alias (`""` when unreadable) and item numbers by slot.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Other {
    pub alias: String,
    pub items: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Match {
    pub mode: GameMode,
    pub arena: Option<Box<crate::arena::Request>>,
    /// Champion alias, lowercase (`jinx`).
    pub alias: String,
    /// The champion's name in the game's language.
    pub champion: String,
    /// What the game calls each champion in the match, by alias.
    pub called: BTreeMap<String, String>,
    pub items: Vec<u32>,
    pub crit: Option<f64>,
    /// Game clock in seconds.
    pub clock: f64,
    pub is_dead: bool,
    pub gold: f64,
    /// Enemy team; `None` when teams cannot be told apart.
    pub enemies: Option<Vec<Other>>,
    /// Teammates without the player; `None` when unreadable.
    pub allies: Option<Vec<Other>>,
    /// `championStats` with augments, runes and items included; all `None` until real.
    pub stats: Option<PlayerStats>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Matchup {
    pub enemies: Option<Vec<Player>>,
    pub allies: Option<Vec<Player>>,
    pub player_stats: Option<PlayerStats>,
}

impl Match {
    /// Canonical champion and build items (non-build items such as wards dropped).
    pub fn scoring_context(&self, mapping: &LiveMapping) -> Result<(String, Vec<String>), MatchError> {
        let champion = mapping.champions.get(&self.alias).ok_or(MatchError::CatalogMissing)?;
        let items = self
            .items
            .iter()
            .filter(|number| !mapping.non_build_items.contains(number))
            .map(|number| mapping.items.get(number).cloned().ok_or(MatchError::CatalogMissing))
            .collect::<Result<_, _>>()?;
        Ok((champion.clone(), items))
    }

    /// The gold to spend: the game reports a fraction of the next one too.
    pub fn whole_gold(&self) -> u32 {
        self.gold.floor().clamp(0.0, f64::from(u32::MAX)) as u32
    }

    /// The Legendaries in the inventory, in slot order.
    pub fn legendaries(&self, mapping: &LiveMapping) -> Vec<String> {
        self.items
            .iter()
            .filter_map(|number| mapping.items.get(number))
            .filter(|id| mapping.is_legendary(id))
            .cloned()
            .collect()
    }

    /// Enemies, allies and live stats for the request. An alias missing from the catalog
    /// travels as an unknown player; a team over the request limits is left out, and a
    /// player whose items would be cut drops the defense stats (a cut could hide penetration).
    pub fn matchup(&self, mapping: &LiveMapping) -> Matchup {
        let players = |team: &[Other]| -> Vec<Player> {
            team.iter()
                .map(|other| Player {
                    champion_id: mapping.champions.get(&other.alias).cloned(),
                    item_ids: other.items.iter().filter_map(|n| mapping.items.get(n).cloned()).collect(),
                })
                .collect()
        };
        let fits = |team: &[Player]| team.iter().all(|p| p.item_ids.len() <= MAX_PLAYER_ITEMS);

        let mut matchup = Matchup::default();
        let mut complete = true;
        if let Some(enemies) = self.enemies.as_deref().filter(|e| e.len() <= MAX_ENEMIES) {
            let mut team = players(enemies);
            complete = fits(&team);
            team.iter_mut().for_each(|p| p.item_ids.truncate(MAX_PLAYER_ITEMS));
            matchup.enemies = Some(team);
        }
        if let Some(allies) = self.allies.as_deref().filter(|a| a.len() <= MAX_ALLIES) {
            let team = players(allies);
            if fits(&team) {
                matchup.allies = Some(team);
            }
        }
        if complete {
            matchup.player_stats = self.stats;
        }
        matchup
    }
}

/// The mode and the clock of a reading, when it is of a match being played.
pub(crate) fn parse_moment(data: &Value) -> Result<(GameMode, f64), MatchError> {
    let game = data.get("gameData").ok_or(MatchError::Invalid)?;
    let mode_name = game.get("gameMode").and_then(Value::as_str).ok_or(MatchError::Invalid)?.to_uppercase();
    let map = game.get("mapNumber").and_then(Value::as_f64);
    let mode = match (mode_name.as_str(), map) {
        ("CHERRY", _) => GameMode::Arena,
        (_, None) => return Err(MatchError::Invalid),
        ("KIWI" | "ARAM_MAYHEM", Some(12.0)) => GameMode::AramMayhem,
        _ => return Err(MatchError::UnsupportedMode),
    };

    let clock = game.get("gameTime").and_then(Value::as_f64).ok_or(MatchError::Invalid)?;
    if !clock.is_finite() || clock < 0.0 {
        return Err(MatchError::Invalid);
    }
    let ended = data
        .pointer("/events/Events")
        .and_then(Value::as_array)
        .is_some_and(|events| events.iter().any(|e| e.get("EventName").and_then(Value::as_str) == Some("GameEnd")));
    if ended { Err(MatchError::Ended) } else { Ok((mode, clock)) }
}

/// The active player's place in `allPlayers`: the only one with their name.
pub(crate) fn own_row(data: &Value) -> Option<usize> {
    let active = data.get("activePlayer")?;
    let named = |field: &'static str| {
        active.get(field).and_then(Value::as_str).filter(|name| !name.is_empty()).map(|name| (field, name))
    };
    let (field, name) = named("riotId").or_else(|| named("summonerName"))?;
    let is_named = |player: &Value| player.get(field).and_then(Value::as_str) == Some(name);
    let mut mine = data.get("allPlayers")?.as_array()?.iter().enumerate().filter(|(_, player)| is_named(player));
    let (index, _) = mine.next()?;
    mine.next().is_none().then_some(index)
}

/// Parses one `allgamedata` reading.
pub fn parse_match(data: &Value, crit_unit: Option<CritUnit>) -> Result<Match, MatchError> {
    let (mode, clock) = parse_moment(data)?;
    let active = data.get("activePlayer").ok_or(MatchError::Invalid)?;
    let all = data.get("allPlayers").and_then(Value::as_array).ok_or(MatchError::Invalid)?;
    let active_index = own_row(data).ok_or(MatchError::Invalid)?;
    let player = &all[active_index];

    let names: BTreeMap<String, String> = all.iter().filter_map(champion_name).collect();
    let called = |alias: &str| names.get(alias).cloned().unwrap_or_else(|| readable_id(alias));

    let stats = active.get("championStats");
    let stat =
        |key: &str| stats.and_then(|s| s.get(key)).and_then(Value::as_f64).filter(|v| v.is_finite() && *v >= 0.0);
    let crit = crit_unit.and_then(|unit| {
        stat("critChance").map(|c| match unit {
            CritUnit::Percent => c / 100.0,
            CritUnit::Fraction => c,
        })
    });
    let is_dead = match player.get("isDead") {
        None => false,
        Some(Value::Bool(dead)) => *dead,
        Some(_) => return Err(MatchError::Invalid),
    };
    let gold = match active.get("currentGold") {
        None => 0.0,
        Some(value) => value.as_f64().filter(|g| g.is_finite() && *g >= 0.0).ok_or(MatchError::Invalid)?,
    };
    // The game start reports Armor 0, MR 0 and 600 Health before the real stats arrive:
    // no champion has both resistances at 0, so there is no verdict until then.
    let stats = match (stat("armor"), stat("magicResist"), stat("maxHealth")) {
        (Some(armor), Some(magic_resist), Some(max_health))
            if max_health > 0.0 && !(armor == 0.0 && magic_resist == 0.0) =>
        {
            let basic_attack = match (stat("attackDamage"), stat("attackSpeed"), stat("critChance"), stat("critDamage"))
            {
                (Some(attack_damage), Some(attack_speed), Some(crit_chance), Some(crit_damage))
                    if attack_damage > 0.0
                        && attack_speed > 0.0
                        && crit_chance <= 1.0
                        && (100.0..=400.0).contains(&crit_damage) =>
                {
                    Some(BasicAttackStats {
                        attack_damage,
                        attack_speed,
                        crit_chance,
                        crit_damage: crit_damage / 100.0,
                    })
                }
                _ => None,
            };
            Some(PlayerStats { armor, magic_resist, max_health, basic_attack })
        }
        _ => None,
    };

    if mode == GameMode::Arena {
        let arena = crate::arena::parse(data, active_index, gold)?;
        let me = &arena.players[active_index];
        return Ok(Match {
            mode,
            alias: me.champion.clone(),
            champion: called(&me.champion),
            called: names,
            items: me.items.clone(),
            crit: Some(arena.stats.crit_chance),
            arena: Some(Box::new(arena)),
            clock,
            is_dead,
            gold,
            enemies: None,
            allies: None,
            stats: None,
        });
    }
    let alias = alias_shown(player).ok_or(MatchError::Invalid)?;
    let items = player_items(player).ok_or(MatchError::Invalid)?;
    let team = player.get("team").and_then(Value::as_str);
    Ok(Match {
        mode,
        arena: None,
        champion: called(&alias),
        called: names,
        alias,
        items,
        crit,
        clock,
        is_dead,
        gold,
        enemies: side(all, team, |same_team, _| !same_team),
        allies: side(all, team, |same_team, index| same_team && index != active_index),
        stats,
    })
}

/// A champion's alias and its name in the game's language.
fn champion_name(player: &Value) -> Option<(String, String)> {
    let name = player.get("championName")?.as_str().filter(|name| !name.is_empty() && name.len() <= 80)?;
    Some((alias_shown(player)?, name.to_owned()))
}

/// The alias of the character shown for a player. The game files name most champions
/// `game_character_displayname_Jinx`, and Aatrox and Seraphine `Character_Aatrox_Name`.
pub(crate) fn alias_shown(player: &Value) -> Option<String> {
    let raw = player.get("rawChampionName")?.as_str()?.to_lowercase();
    let alias = raw
        .strip_prefix(ALIAS_PREFIX)
        .or_else(|| raw.strip_prefix("character_").and_then(|rest| rest.strip_suffix("_name")))?;
    (!alias.is_empty()).then(|| alias.to_owned())
}

/// The name `alias_shown` reads `alias` from.
pub(crate) fn raw_name(alias: &str) -> String {
    format!("{ALIAS_PREFIX}{alias}")
}

fn player_items(player: &Value) -> Option<Vec<u32>> {
    let mut slots = player
        .get("items")?
        .as_array()?
        .iter()
        .map(|item| Some((item.get("slot")?.as_i64()?, positive_id(item.get("itemID")?)?)))
        .collect::<Option<Vec<_>>>()?;
    slots.sort_by_key(|(slot, _)| *slot);
    Some(slots.into_iter().map(|(_, id)| id).collect())
}

fn positive_id(value: &Value) -> Option<u32> {
    value.as_u64().filter(|id| *id > 0).and_then(|id| u32::try_from(id).ok())
}

/// The players `keep(same team as me, place)` selects. `None` when any team is unreadable:
/// a half-known team would give a wrong matchup.
fn side(all: &[Value], team: Option<&str>, keep: impl Fn(bool, usize) -> bool) -> Option<Vec<Other>> {
    let known = |t: &&str| matches!(*t, "ORDER" | "CHAOS");
    let team = team.filter(known)?;
    let mut members = Vec::new();
    for (index, other) in all.iter().enumerate() {
        let other_team = other.get("team").and_then(Value::as_str).filter(known)?;
        if keep(other_team == team, index) {
            members.push(Other { alias: alias_shown(other).unwrap_or_default(), items: lenient_items(other) });
        }
    }
    Some(members)
}

/// Another player's items: malformed entries are skipped, never fatal.
pub(crate) fn lenient_items(player: &Value) -> Vec<u32> {
    let mut slots: Vec<(i64, u32)> = player
        .get("items")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|item| item.is_object())
        .filter_map(|item| {
            let slot = item.get("slot").and_then(Value::as_i64).unwrap_or(0);
            Some((slot, positive_id(item.get("itemID")?)?))
        })
        .collect();
    slots.sort_by_key(|(slot, _)| *slot);
    slots.into_iter().map(|(_, id)| id).collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const KIWI: &str = include_str!("../../testdata/recorded/kiwi_teams_16.23.json");

    fn kiwi() -> Value {
        serde_json::from_str(KIWI).expect("fixture is valid JSON")
    }

    #[test]
    fn recorded_mayhem_reading() {
        let m = parse_match(&kiwi(), None).expect("a valid reading");
        assert_eq!(m.mode, GameMode::AramMayhem);
        assert_eq!(m.alias, "leesin");
        assert_eq!(m.items, [3177, 1001, 6692, 6610, 3156, 220013]);
        assert_eq!(m.crit, None, "live reads never send crit");
        let enemies = m.enemies.expect("both teams readable");
        let allies = m.allies.expect("both teams readable");
        assert_eq!(enemies.len(), 5);
        assert_eq!(allies.iter().map(|a| a.alias.as_str()).collect::<Vec<_>>(), ["akali", "karthus", "jax", "jinx"]);
        // The Mayhem Hubris variant keeps its own number.
        assert!(enemies.iter().any(|e| e.alias == "jayce" && e.items.contains(&126697)));
        let stats = m.stats.expect("real stats");
        assert!((stats.armor - 134.69).abs() < 0.01);
    }

    #[test]
    fn champions_the_game_names_the_newer_way_are_read_too() {
        let mut data = kiwi();
        data["allPlayers"][4]["rawChampionName"] = json!("Character_Aatrox_Name");
        data["allPlayers"][0]["rawChampionName"] = json!("Character_Seraphine_Name");
        let m = parse_match(&data, None).expect("a valid reading");
        assert_eq!(
            (m.alias.as_str(), m.allies.expect("both teams readable")[0].alias.as_str()),
            ("aatrox", "seraphine")
        );
    }

    #[test]
    fn load_screen_and_broken_stats_are_not_a_verdict() {
        let mut data = kiwi();
        for stats in [
            json!({"armor": 0, "magicResist": 0, "maxHealth": 600}),
            json!({"armor": 30, "magicResist": 0, "maxHealth": 0}),
            json!({"armor": -10, "magicResist": 45, "maxHealth": 2000}),
            json!({"armor": "60", "magicResist": 45, "maxHealth": 2000}),
            json!({"armor": 60, "magicResist": null, "maxHealth": 2000}),
            json!({"armor": true, "magicResist": 45, "maxHealth": 2000}),
            json!({}),
        ] {
            data["activePlayer"]["championStats"] = stats.clone();
            assert_eq!(parse_match(&data, None).expect("the match is fine").stats, None, "{stats}");
        }
        // Armor shredded to 0 is a real reading.
        data["activePlayer"]["championStats"] = json!({"armor": 0.0, "magicResist": 30.0, "maxHealth": 2000.0});
        let stats = parse_match(&data, None).expect("valid").stats.expect("a verdict");
        assert_eq!((stats.armor, stats.magic_resist), (0.0, 30.0));
    }

    #[test]
    fn the_other_team_is_the_enemy_on_either_side() {
        let mut data = kiwi();
        data["activePlayer"]["riotId"] = json!("Player 6#TEST");
        let m = parse_match(&data, None).expect("valid");
        assert_eq!(m.alias, "caitlyn");
        let enemies = m.enemies.expect("both teams readable");
        assert_eq!(
            enemies.iter().map(|e| e.alias.as_str()).collect::<Vec<_>>(),
            ["akali", "karthus", "jax", "jinx", "leesin"]
        );
        assert_eq!(m.allies.expect("both teams readable").len(), 4);
    }

    #[test]
    fn mode_gates() {
        let mut data = kiwi();
        assert_eq!(parse_match(&data, None).map(|m| m.mode), Ok(GameMode::AramMayhem));
        data["gameData"]["gameMode"] = json!("ARAM");
        assert_eq!(parse_match(&data, None), Err(MatchError::UnsupportedMode));
        data["gameData"] = json!({"gameMode": "cherry", "mapNumber": 30, "gameTime": 3});
        assert_eq!(parse_match(&data, None).map(|m| m.mode), Ok(GameMode::Arena));
    }

    #[test]
    fn rejects_what_would_mislead_the_ranking() {
        let ended = {
            let mut d = kiwi();
            d["events"] = json!({"Events": [{"EventName": "GameStart"}, {"EventName": "GameEnd"}]});
            d
        };
        assert_eq!(parse_match(&ended, None), Err(MatchError::Ended));

        let mut zero_item = kiwi();
        zero_item["allPlayers"][4]["items"][0]["itemID"] = json!(0);
        assert_eq!(parse_match(&zero_item, None), Err(MatchError::Invalid));

        let mut twin = kiwi();
        twin["allPlayers"][0]["riotId"] = json!("Fixture player#TEST");
        assert_eq!(parse_match(&twin, None), Err(MatchError::Invalid), "two players match the identity");

        let mut gold = kiwi();
        gold["activePlayer"]["currentGold"] = json!(true);
        assert_eq!(parse_match(&gold, None), Err(MatchError::Invalid));

        let mut clock = kiwi();
        clock["gameData"]["gameTime"] = json!(-1.0);
        assert_eq!(parse_match(&clock, None), Err(MatchError::Invalid));
    }

    #[test]
    fn falls_back_to_summoner_name_and_tolerates_other_players() {
        let mut data = kiwi();
        data["activePlayer"]["riotId"] = json!("");
        data["activePlayer"]["summonerName"] = json!("Lee");
        data["allPlayers"][4]["summonerName"] = json!("Lee");
        data["allPlayers"][5]["items"][0] = json!("junk");
        data["allPlayers"][6]["items"] = json!(null);
        data["allPlayers"][7]["items"] = json!([
            {"itemID": "3135", "slot": 0}, {"itemID": true, "slot": 1}, {"slot": 2},
            {"itemID": -1, "slot": 3}, null, {"itemID": 3135}
        ]);
        data["allPlayers"][8]["rawChampionName"] = json!(null);
        data["allPlayers"][9]["rawChampionName"] = json!("TargetDummy");
        let m = parse_match(&data, None).expect("valid");
        assert_eq!(m.alias, "leesin");
        let enemies = m.enemies.expect("teams");
        assert_eq!(enemies[0].items, [3008, 2031, 6699, 3031, 2020, 220013]);
        assert_eq!(enemies[1].items, [] as [u32; 0]);
        assert_eq!(enemies[2].items, [3135], "a slotless item still counts");
        assert_eq!((enemies[3].alias.as_str(), enemies[4].alias.as_str()), ("", ""), "unknown, still an enemy");

        let mut unknown_team = kiwi();
        unknown_team["allPlayers"][7]["team"] = json!("NEUTRAL");
        let m = parse_match(&unknown_team, None).expect("the match itself is fine");
        assert_eq!((m.enemies, m.allies), (None, None));
    }

    #[test]
    fn crit_units() {
        let mut data = kiwi();
        data["activePlayer"]["championStats"]["critChance"] = json!(25.0);
        assert_eq!(parse_match(&data, Some(CritUnit::Percent)).expect("valid").crit, Some(0.25));
        assert_eq!(parse_match(&data, Some(CritUnit::Fraction)).expect("valid").crit, Some(25.0));
    }

    fn mapping() -> LiveMapping {
        serde_json::from_value(json!({
            "snapshot_id": "s",
            "champions": {"leesin": "lee_sin", "jinx": "jinx"},
            "items": {"1": "a", "2": "b", "3340": "ward"},
            "non_build_items": [3340],
        }))
        .expect("valid mapping")
    }

    fn player(alias: &str, items: Vec<u32>) -> Other {
        Other { alias: alias.into(), items }
    }

    #[test]
    fn matchup_limits() {
        let stats = PlayerStats { armor: 50.0, magic_resist: 40.0, max_health: 2000.0, basic_attack: None };
        let mut m = parse_match(&kiwi(), None).expect("valid");
        m.stats = Some(stats);

        // Unknown aliases and items travel as unknown; stats stay.
        m.enemies = Some(vec![player("jinx", vec![1, 999]), player("", vec![])]);
        let matchup = m.matchup(&mapping());
        let enemies = matchup.enemies.expect("enemies sent");
        assert_eq!(enemies[0].champion_id.as_deref(), Some("jinx"));
        assert_eq!(enemies[0].item_ids, ["a"]);
        assert_eq!(enemies[1].champion_id, None);
        assert_eq!(matchup.player_stats, Some(stats));

        // An enemy whose items would be cut drops the defense stats, not the enemies.
        m.enemies = Some(vec![player("jinx", vec![1; 11])]);
        let matchup = m.matchup(&mapping());
        assert_eq!(matchup.enemies.expect("sent")[0].item_ids.len(), MAX_PLAYER_ITEMS);
        assert_eq!(matchup.player_stats, None);

        // Allies travel with their items mapped, for the synergy.
        m.allies = Some(vec![player("leesin", vec![2, 999]), player("jinx", vec![1])]);
        let allies = m.matchup(&mapping()).allies.expect("allies sent");
        assert_eq!(allies[0].champion_id.as_deref(), Some("lee_sin"));
        assert_eq!(
            allies.iter().map(|a| a.item_ids.clone()).collect::<Vec<_>>(),
            [vec!["b".to_owned()], vec!["a".to_owned()]]
        );

        // A custom lobby with six enemies sends no matchup but keeps the stats.
        m.enemies = Some(vec![player("jinx", vec![]); 6]);
        let matchup = m.matchup(&mapping());
        assert_eq!(matchup.enemies, None);
        assert_eq!(matchup.player_stats, Some(stats));
    }

    #[test]
    fn scoring_context_drops_wards_and_refuses_unknown_items() {
        let mut m = parse_match(&kiwi(), None).expect("valid");
        m.items = vec![1, 3340, 2];
        assert_eq!(m.scoring_context(&mapping()), Ok(("lee_sin".into(), vec!["a".into(), "b".into()])));
        m.items = vec![1, 7];
        assert_eq!(m.scoring_context(&mapping()), Err(MatchError::CatalogMissing));
    }
}
