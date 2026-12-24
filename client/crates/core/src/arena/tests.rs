use super::{
    Phase, Request, Tracker,
    hud::{Hud, Knowledge, Row},
};
use crate::{game::parse_match, testing::Reader};
use serde_json::{Value, json};

fn data(count: usize) -> Value {
    let players = (0..count)
        .map(|i| {
            json!({"riotId":format!("p{i}"), "championName":format!("test{i}"),
        "level":8,"team":"ORDER","items":[{"itemID":223135,"slot":2},{"itemID":223036,"slot":1}]})
        })
        .collect::<Vec<_>>();
    json!({"gameData":{"gameMode":"CHERRY","gameTime":120.5},"allPlayers":players,
        "activePlayer":{"riotId":"p1","currentGold":750,"level":9,
        "championStats":{"attackDamage":225,"abilityPower":100,"currentHealth":1200,"maxHealth":1700,"armor":101,
           "magicResist":73,"attackSpeed":1.03,"abilityHaste":25,"critChance":35,"critDamage":210,
           "physicalLethality":18,"armorPenetrationPercent":0.65,"magicPenetrationFlat":23,"magicPenetrationPercent":40}}
    })
}

fn parsed(v: &Value) -> Request {
    *parse_match(v, false, None).expect("match").arena.expect("Arena")
}

#[test]
fn cherry_uses_subteams_preserves_stats_and_does_not_emit_names() {
    for (size, count) in [(2, 16), (3, 18)] {
        let mut input = data(count);
        for (i, p) in input["allPlayers"].as_array_mut().expect("players").iter_mut().enumerate() {
            p["subteamId"] = json!(i % (count / size) + 1);
            p["teamID"] = json!(100);
        }
        let r = parsed(&input);
        assert_eq!(r.active_index, 1);
        assert_eq!(r.players.len(), count);
        assert_eq!(r.players.iter().filter(|p| p.team.as_deref() == Some("2")).count(), size);
        assert_eq!(r.players[1].level, 9);
        assert_eq!(r.players[0].items, [223036, 223135]);
        assert_eq!(r.gold, 750.0);
        let s = &r.stats;
        assert_eq!((s.max_health, s.current_health, s.armor, s.magic_resist), (1700.0, Some(1200.0), 101.0, 73.0));
        assert_eq!((s.attack_damage, s.ability_power, s.attack_speed, s.ability_haste), (225.0, 100.0, 1.03, 25.0));
        assert_eq!((s.lethality, s.armor_pen_pct, s.magic_pen_flat, s.magic_pen_pct), (18.0, 0.35, 23.0, 0.4));
        assert_eq!((s.crit_chance, s.crit_damage), (0.35, 2.1));
        assert!(!serde_json::to_string(&r).expect("serializable").contains("riotId"));
    }
}

#[test]
fn event_fallback_deduplicates_kills_and_purchases_and_only_team_elimination_retires_a_team() {
    let mut input = data(8);
    input["allPlayers"][0]["subteamID"] = json!(3);
    input["allPlayers"][0]["teamHealth"] = json!(45);
    input["allPlayers"][1]["scores"] = json!({"kills":7});
    input["events"] = json!({"Events":[{"EventName":"RoundStart","Round":4},
        {"EventID":10,"EventName":"ChampionKill","KillerName":"p1","VictimName":"p0","Assisters":["p3"]},
        {"EventID":10,"EventName":"ChampionKill","KillerName":"p1","VictimName":"p0"},
        {"EventID":11,"EventName":"ItemPurchased","ItemID":220000,"PlayerName":"p1"},
        {"EventID":11,"EventName":"ItemPurchased","ItemID":220000,"PlayerName":"p1"},
        {"EventName":"ItemPurchased","ItemID":223047,"PlayerName":"p0"}]});
    let r = parsed(&input);
    assert_eq!((r.players[1].kills, r.players[0].deaths, r.players[3].assists), (7, 1, 1));
    assert_eq!((r.round, r.phase, r.team_health["3"]), (4, Phase::Combat, 45));
    assert_eq!(r.history.purchased_anvils, 1);
    assert!(r.history.seen_items.is_empty());
    input["events"]["Events"]
        .as_array_mut()
        .expect("events")
        .extend([json!({"EventName":"TeamEliminated","TeamID":3}), json!({"EventName":"RoundEnd","Round":4})]);
    let next = parsed(&input);
    assert_eq!((next.phase, next.team_health["3"]), (Phase::Preparation, 0));
}

#[test]
fn portraits_group_unknown_sides_and_a_late_join_keeps_numeric_ids() {
    let mut input = data(8);
    input["allPlayers"][4]["subteamId"] = json!(7);
    input["allPlayers"][5]["subteamId"] = json!(7);
    let mut r = parsed(&input);
    assert!(r.players[1].team.is_none());
    let row = |emblem, champions, next| Row { emblem, champions, next, health: None, eliminated: false };
    let mut hud = Hud {
        phase: Phase::Preparation,
        round: None,
        teams: vec![row("krug", vec!["test0", "test1"], false), row("poro", vec![], false)],
    };
    let mut memory = Knowledge::default();
    let reader = Reader::default();
    memory.read(&hud, &mut r, &reader);
    assert_eq!(r.players[0].team.as_deref(), Some("krug"));
    hud.teams[1] = row("poro", vec!["test4", "test5"], true);
    memory.read(&hud, &mut r, &reader);
    assert_eq!(r.next_team.as_deref(), Some("7"));
    hud.teams[1].champions.clear();
    hud.teams[1].eliminated = true;
    memory.read(&hud, &mut r, &reader);
    assert!(r.next_team.is_none());
    assert_eq!(r.team_health["7"], 0);
    let mut next = parsed(&input);
    memory.assign(&mut next);
    assert_eq!(next.players[1].team.as_deref(), Some("krug"));
}

#[test]
fn sticky_history_outlives_sales_and_never_confuses_a_gold_delta_with_a_confirmed_anvil() {
    let mut tracker = Tracker::default();
    let mut input = data(8);
    let mut r = parsed(&input);
    tracker.observe(&mut r, None, 10.0);
    r.team_health.insert("poro".into(), 0);
    r.phase = Phase::Preparation;
    r.round = 2;
    r.next_team = Some("wolf".into());
    input["activePlayer"]["currentGold"] = json!(0);
    input["allPlayers"][1]["items"] = json!([]);
    input["gameData"]["round"] = json!(3);
    let mut after = parsed(&input);
    tracker.observe(&mut after, Some(&r), 11.0);
    assert_eq!(after.history.seen_items, [223036, 223135]);
    assert_eq!(after.history.purchased_anvils, 0);
    assert_eq!(after.team_health["poro"], 0);
    assert!(after.next_team.is_none());
    assert_eq!(after.phase, Phase::Unknown);
}

#[test]
fn round_8_brings_a_fifth_augment() {
    let mut tracker = Tracker::default();
    let mut request = parsed(&data(8));
    for id in ["deft", "goliath", "recursion", "stats"] {
        request.augments.insert(id.into(), 1);
    }
    request.round = 7;
    assert!(!tracker.picked_unranked(&mut request, "tap_dancer".into(), 3));
    assert!(tracker.picked_unranked(&mut request, "deft".into(), 3), "a level needs no slot");
    request.round = 8;
    assert!(tracker.picked_unranked(&mut request, "tap_dancer".into(), 3));
    assert!(!tracker.picked_unranked(&mut request, "juiced".into(), 3), "five is the most");
    assert_eq!((request.augments.len(), request.augments["deft"]), (5, 2));
}
