//! The panel and the cards of the Arena.

use super::{
    super::*,
    arena::{ALL, CLEAVER, Moment, Pick, SAVING},
};

fn pt() -> Locale {
    Locale::get("pt_br")
}

fn moment(name: &str) -> Moment {
    ALL.into_iter().find(|(known, _)| *known == name).expect("a situation").1
}

fn track(moment: &Moment) -> Track {
    let panel = moment.view(pt()).panel.expect("no card is on screen");
    let Body::Track(track) = panel.body else { panic!("the shop") };
    *track
}

#[test]
fn the_legendary_to_save_for_leads_over_what_the_gold_already_buys() {
    let shop = const { &[Pick { cost: 1500, ..CLEAVER }] };
    let track = track(&Moment { shop, ..SAVING });
    let Main::Buy(hero) = &track.main else { panic!("something to buy") };
    let leads = hero.slot.piece.as_ref().map(|piece| piece.id.as_str());
    assert_eq!((leads, hero.slot.ring), (Some("trinity_force"), Some(78)));
    let affordable: Vec<_> = track.rivals[0].rows.iter().map(|row| row.piece.id.as_str()).collect();
    assert_eq!((track.rivals[0].title.as_str(), affordable), ("Já dá para comprar", vec!["black_cleaver"]));
}

#[test]
fn a_component_counts_in_the_arena_too() {
    let ring = |bag, gold| {
        let Main::Buy(hero) = track(&Moment { bag, gold, ..SAVING }).main else { panic!("something to buy") };
        (hero.slot.ring, hero.gold.map(|line| line.text))
    };
    let expected = (Some(60), Some("faltam 1.000 de ouro".to_owned()));
    assert_eq!(ring(&["guardian_s_hammer"], 1500), expected);
    assert_eq!(ring(&["guardian_s_hammer", "sheen"], 600), expected);
}

#[test]
fn a_sale_counts_the_gold_it_gives_back() {
    let sale = |gold| {
        let Main::Sale(sale) = track(&Moment { gold, ..moment("arena_swap") }).main else { panic!("a sale") };
        sale.gold.map(|line| (line.text, line.ready))
    };
    assert_eq!(sale(750), Some(("dá para comprar".into(), true)), "2,500 less the 1,750 of the old item");
    assert_eq!(sale(700), Some(("faltam 50 de ouro".into(), false)));
}

#[test]
fn a_team_that_heals_is_told_with_the_item_that_answers_it() {
    let alerts = |moment: Moment| {
        let against = moment.view(pt()).panel.and_then(|panel| panel.against).expect("a team to face");
        let pairs = against.alerts.into_iter().map(|alert| (alert.title, alert.piece.map(|piece| piece.id)));
        pairs.collect::<Vec<_>>()
    };
    let heals = "Eles curam muito".to_owned();
    assert!(alerts(moment("arena_swap")).contains(&(heals.clone(), Some("chempunk_chainsword".into()))));
    assert!(alerts(SAVING).contains(&(heals.clone(), None)), "nothing on sale cuts it");
    assert!(alerts(Moment { heals: 0.2, ..SAVING }).iter().all(|(title, _)| *title != heals));
}

#[test]
fn a_card_of_an_augment_held_says_the_level_it_reaches() {
    let view = moment("arena_upgrade").view(pt());
    let lines: Vec<&str> = view.badges.iter().map(|badge| badge.line.as_str()).collect();
    assert_eq!(lines[0], "Sobe para o nível 2");
    assert!(!lines[1].contains("nível"), "{lines:?}");
}

/// Zealot trails the others in its many games, which is a reason to let it go and no trap.
#[test]
fn a_card_to_give_up_says_what_goes_with_it() {
    let view = moment("arena_removal").view(pt());
    let said = |badge: &BadgeView| (badge.tag.clone(), badge.line.clone(), badge.value.clone());
    let expected = [
        ("2ª opção", "Você fica sem o efeito dele", "−5,6"),
        ("3ª opção", "Você perde 27% do dano", "−8,2"),
        ("Tire este", "Você perde 17% do dano", "−1,2"),
    ];
    let expected = expected.map(|(tag, line, value)| (tag.to_owned(), line.to_owned(), value.to_owned()));
    assert_eq!(view.badges.iter().map(said).collect::<Vec<_>>(), expected);
}

#[test]
fn an_offer_worth_less_than_a_new_roll_has_no_best_card() {
    let view = moment("arena_reroll").view(pt());
    assert!(view.badges.iter().all(|badge| !badge.best));
    let notice = view.offer.and_then(|offer| offer.notice).expect("what to do instead");
    assert_eq!(notice.text, "Uma nova rolagem rende em média 2,9 a mais", "from the best card, not from zero");
}

#[test]
fn two_shards_are_a_tie_only_when_they_give_about_the_same() {
    let tie = |second: f64| {
        let moment = moment("arena_shards");
        let mut decision = moment.decision(pt());
        decision.ranked[0].score = 0.4;
        decision.ranked[1].score = second;
        moment.view_of(decision, pt()).badges.iter().any(|badge| badge.tag == "Quase empate")
    };
    assert!(!tie(0.2), "half of the best is no tie, however few points of top 4 a shard is worth");
    assert!(tie(0.38));
}

#[test]
fn a_build_without_results_is_not_called_the_one_that_wins() {
    let title = |top4| {
        let mut decision = SAVING.decision(pt());
        decision.route.as_mut().expect("a build").top4 = top4;
        SAVING.view_of(decision, pt()).panel.expect("the shop").title
    };
    assert_eq!((title(Some(0.68)).as_str(), title(None).as_str()), ("Build mais vencedora", "Arena"));
}
