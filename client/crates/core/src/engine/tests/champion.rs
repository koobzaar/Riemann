//! The game names a player after the character on screen. Their champion stays the one they play.

use super::*;

/// Jinx and Caitlyn in the recorded reading, on the player's team and on the other one.
const ALLY: usize = 3;
const ENEMY: usize = 5;
/// Who gets possessed in Arena.
const VICTIM: usize = 4;

fn raw(character: &str) -> Value {
    json!(format!("game_character_displayname_{character}"))
}

/// `data` at `clock`, with the player in `seat` shown as `character`.
fn shown(data: &Value, seat: usize, character: &str, clock: f64) -> Value {
    let mut data = data.clone();
    data["gameData"]["gameTime"] = json!(clock);
    data["allPlayers"][seat]["rawChampionName"] = raw(character);
    data["allPlayers"][seat]["championName"] = json!(format!("The {character}"));
    data
}

/// The same, shown as the player in `victim`, with their items and what the stats become.
fn possessing(data: &Value, seat: usize, victim: usize, clock: f64) -> Value {
    let mut data = data.clone();
    data["gameData"]["gameTime"] = json!(clock);
    for field in ["rawChampionName", "championName", "items"] {
        data["allPlayers"][seat][field] = data["allPlayers"][victim][field].clone();
    }
    data["activePlayer"]["championStats"]["armor"] = json!(300.0);
    data
}

/// A match in Arena, where the one possessed holds another item than everyone else.
fn arena() -> Value {
    let mut data = super::arena::lobby(1050.0);
    for (seat, player) in data["allPlayers"].as_array_mut().expect("players").iter_mut().enumerate() {
        player["rawChampionName"] = raw(player["championName"].as_str().expect("named"));
        player["items"] = json!([{ "slot": 0, "itemID": if seat == VICTIM { 223031 } else { 223135 } }]);
    }
    data
}

fn read(h: &mut Harness, data: Value) -> Vec<Effect> {
    h.send(Event::Game(Ok(data)))
}

fn playing(h: &Harness) -> Match {
    h.engine.session.game.clone().expect("in a match")
}

/// A match followed since `data`, with the catalog.
fn in_match_of(data: &Value) -> Harness {
    let mut h = Harness::with(Arc::new(Recorded::default()));
    read(&mut h, data.clone());
    let asked = h.grab(shows(Panel::None));
    h.settle(asked);
    read(&mut h, data.clone());
    h
}

/// Reads `changes` one after the other: the match of `own` goes on as if none had come.
fn assert_unnoticed(own: &Value, changes: &[Value]) {
    let mut h = in_match_of(own);
    let (before, picks) = (playing(&h), h.engine.session.picks.clone());
    for change in changes {
        let effects = read(&mut h, change.clone());
        assert_eq!(Match { clock: before.clock, ..playing(&h) }, before);
        assert_eq!(h.engine.session.picks, picks);
        assert!(work(&effects).is_none(), "nothing to ask");
    }
}

#[test]
fn a_form_a_disguise_or_a_spell_does_not_change_who_a_player_is() {
    let mayhem = recorded(&[NEEDLESSLY_LARGE_ROD, HEXTECH_GUNBLADE]);
    for (match_, seats, copied) in [(&mayhem, [PLAYER, ALLY, ENEMY], "Karthus"), (&arena(), [0, 1, 7], "Jhin")] {
        for seat in seats {
            for (champion, character) in [
                ("Gnar", "GnarBig"),
                ("Kled", "KledRider"),
                ("Anivia", "AniviaEgg"),
                ("Neeko", copied),
                ("Neeko", "Red_Minion_Wizard"),
                ("Ashe", "LuluPolymorphCritter"),
            ] {
                println!("{champion} in seat {seat} shown as {character}");
                let own = shown(match_, seat, champion, 747.0);
                assert_unnoticed(&own, &[748.0, 749.0].map(|clock| shown(&own, seat, character, clock)));
            }
        }
    }
}

#[test]
fn a_possession_lends_neither_the_champion_nor_the_items_nor_the_stats() {
    // Without a Legendary yet: the victim's would be taken for the first one bought.
    let mayhem = recorded(&[NEEDLESSLY_LARGE_ROD]);
    for (match_, me, seat, victim) in [
        (&mayhem, PLAYER, PLAYER, ENEMY),
        (&mayhem, PLAYER, ENEMY, ALLY),
        (&arena(), 0, 0, VICTIM),
        (&arena(), 0, 7, VICTIM),
    ] {
        println!("Viego in seat {seat} as the player in {victim}");
        let own = shown(match_, seat, "Viego", 747.0);
        let possessed = |clock| {
            let mut data = possessing(&own, seat, victim, clock);
            if seat != me {
                data["activePlayer"] = own["activePlayer"].clone();
            }
            data
        };
        let changes = [
            possessed(748.0),
            shown(&possessed(749.0), seat, "LuluPolymorphCritter", 749.0),
            possessed(750.0),
            shown(&own, seat, "Viego", 751.0),
            // Who died in a form may be possessed in it.
            shown(&possessed(752.0), seat, "GnarBig", 752.0),
            shown(&possessed(762.0), seat, "GnarBig", 762.0),
        ];
        assert_unnoticed(&own, &changes);
    }
}

#[test]
fn the_player_s_stats_are_followed_while_another_player_possesses_someone() {
    let own = shown(&recorded(&[NEEDLESSLY_LARGE_ROD]), ENEMY, "Viego", 747.0);
    let mut h = in_match_of(&own);
    let mut possessed = possessing(&own, ENEMY, ALLY, 748.0);
    possessed["activePlayer"]["championStats"]["armor"] = json!(123.0);
    read(&mut h, possessed);
    assert_eq!(playing(&h).stats.map(|stats| stats.armor), Some(123.0));
}

#[test]
fn what_is_bought_in_a_disguise_counts() {
    let both = recorded(&[NEEDLESSLY_LARGE_ROD, SHADOWFLAME]);
    for (bought_at, known_by) in [(750.0, 750.0), (748.0, 764.0)] {
        println!("disguised at 748, bought at {bought_at}");
        let neeko = shown(&recorded(&[NEEDLESSLY_LARGE_ROD]), PLAYER, "Neeko", 747.0);
        let mut h = in_match_of(&neeko);
        for clock in [748.0, 749.0, 750.0, 764.0].into_iter().take_while(|clock| *clock <= known_by) {
            read(&mut h, shown(if clock < bought_at { &neeko } else { &both }, PLAYER, "Jinx", clock));
        }
        let game = playing(&h);
        assert_eq!((game.alias.as_str(), game.items), ("neeko", vec![NEEDLESSLY_LARGE_ROD, SHADOWFLAME]));
    }
}

#[test]
fn nothing_of_a_change_the_app_was_opened_in_stays_once_it_ends() {
    for (champion, character) in [("Gnar", "GnarBig"), ("Viego", "Caitlyn"), ("Neeko", "Red_Minion_Wizard")] {
        let own = shown(&recorded(&[NEEDLESSLY_LARGE_ROD]), PLAYER, champion, 747.0);
        let changed = match champion {
            "Viego" => possessing(&own, PLAYER, ENEMY, 747.0),
            _ => shown(&own, PLAYER, character, 747.0),
        };
        let expected = playing(&in_match_of(&own));
        // The catalog comes with the first analysis, which waits for the game to have the focus.
        for ended_first in [false, true] {
            println!("{champion} first seen as {character}, over before the catalog came: {ended_first}");
            let mut h = Harness::with(Arc::new(Recorded::default()));
            read(&mut h, changed.clone());
            if ended_first {
                read(&mut h, own.clone());
            }
            let asked = h.grab(shows(Panel::None));
            h.settle(asked);
            let asked = read(&mut h, own.clone());
            assert_eq!(playing(&h), expected);
            h.settle(asked);
            assert_eq!(h.engine.status, Status::Recommendations);
            read(&mut h, changed.clone());
            assert_eq!(playing(&h), expected, "and it holds from then on");
        }
    }
}

#[test]
fn a_form_seen_first_gives_way_to_a_champion_two_players_have() {
    let own = shown(&shown(&arena(), 0, "Gnar", 120.0), 7, "Gnar", 120.0);
    let mut h = in_match_of(&shown(&own, 0, "GnarBig", 120.0));
    read(&mut h, own);
    assert_eq!(playing(&h).alias, "gnar");
}

#[test]
fn a_clock_a_little_behind_in_the_middle_of_a_change_keeps_the_champion() {
    let own = shown(&recorded(&[NEEDLESSLY_LARGE_ROD]), PLAYER, "Gnar", 747.0);
    let mut h = in_match_of(&own);
    for clock in [737.0, 738.0] {
        read(&mut h, shown(&own, PLAYER, "GnarBig", clock));
        assert_eq!(playing(&h).alias, "gnar");
    }
}

#[test]
fn the_same_players_have_other_champions_in_the_next_match() {
    let mut h = in_match_of(&recorded(&[NEEDLESSLY_LARGE_ROD]));
    let mut next = shown(&recorded(&[]), PLAYER, "Jinx", 5.0);
    next["allPlayers"][ALLY]["rawChampionName"] = raw("LeeSin");
    for _ in 0..2 {
        read(&mut h, next.clone());
        let game = playing(&h);
        let allies: Vec<&str> = game.allies.iter().flatten().map(|ally| ally.alias.as_str()).collect();
        assert_eq!((game.alias.as_str(), &allies[..]), ("jinx", &["akali", "karthus", "jax", "leesin"][..]));
    }
}

#[test]
fn players_of_one_name_are_not_taken_for_one_player() {
    let mut data = recorded(&[NEEDLESSLY_LARGE_ROD]);
    for seat in 5..10 {
        data["allPlayers"][seat]["riotId"] = json!("Bot#");
    }
    // Without the catalog, which would tell most of them apart.
    let mut h = Harness::with(Arc::new(Recorded::default()));
    read(&mut h, data);
    let game = playing(&h);
    let enemies: Vec<&str> = game.enemies.iter().flatten().map(|enemy| enemy.alias.as_str()).collect();
    assert_eq!(enemies, ["caitlyn", "jayce", "ziggs", "gangplank", "thresh"]);
}
