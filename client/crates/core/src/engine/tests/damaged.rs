//! Readings of the game damaged at random, as a patch could change them.

use super::*;
use crate::testing::{Dice, damage};

fn arena(clock: f64) -> Value {
    let players: Vec<Value> = (0..18)
        .map(|index| {
            json!({
                "riotId": format!("p{index}"), "championName": "Jinx", "rawChampionName": "game_character_displayname_Jinx",
                "level": 8, "team": "ORDER", "subteamId": index / 3 + 1, "teamHealth": 60, "isDead": false,
                "scores": { "kills": 2, "deaths": 1, "assists": 3 },
                "items": [{ "itemID": 223135, "slot": 2 }, { "itemID": 220000, "slot": 1 }],
            })
        })
        .collect();
    json!({
        "gameData": { "gameMode": "CHERRY", "gameTime": clock, "mapNumber": 30 },
        "allPlayers": players,
        "events": { "Events": [
            { "EventID": 1, "EventName": "RoundStart", "Round": 4 },
            { "EventID": 2, "EventName": "ChampionKill", "KillerName": "p1", "VictimName": "p0", "Assisters": ["p2"] },
            { "EventID": 3, "EventName": "ItemPurchased", "ItemID": 220000, "PlayerName": "p1" },
        ] },
        "activePlayer": {
            "riotId": "p1", "currentGold": 1750.0, "level": 9,
            "championStats": {
                "attackDamage": 225, "abilityPower": 100, "currentHealth": 1200, "maxHealth": 1700, "armor": 101,
                "magicResist": 73, "attackSpeed": 1.03, "abilityHaste": 25, "critChance": 35, "critDamage": 210,
                "physicalLethality": 18, "armorPenetrationPercent": 0.65, "magicPenetrationFlat": 23,
                "magicPenetrationPercent": 40,
            },
        },
    })
}

#[test]
fn a_damaged_reading_of_the_game_never_breaks_the_match() {
    let mut analyzed = 0;
    for seed in 0..150 {
        println!("seed {seed}");
        let mut dice = Dice(seed);
        let in_arena = dice.roll(2) == 0;
        let read = |clock| if in_arena { arena(clock) } else { recorded(&[NEEDLESSLY_LARGE_ROD, HEXTECH_GUNBLADE]) };
        let mut h = Harness::with(Arc::new(Recorded::default()));
        for second in 0..5 {
            let mut reading = read(300.0 + f64::from(second));
            for _ in 0..dice.roll(4) {
                damage(&mut reading, &mut dice);
            }
            h.now += 1.0;
            h.send(Event::Game(Ok(reading)));
            let effects = h.grab(Capture::Seen { client: QHD, panel: Panel::None });
            if let Some(asked) = work(&effects) {
                let answer = h.answer(asked);
                h.send(answer);
                analyzed += 1;
            }
        }
    }
    assert!(analyzed > 100, "{analyzed}: what is left of a reading is used");
}
