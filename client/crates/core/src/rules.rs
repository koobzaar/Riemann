//! When the overlay shows what: buy windows, the item view state, and what a new analysis
//! depends on.

use crate::{
    api::{GameMode, LiveMapping},
    game::{Match, Other},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DisplayState {
    #[default]
    Hidden,
    /// The full Build panel: the player can buy now.
    Shop,
    /// The Build panel minimized to its bar.
    Chip,
}

const RESPAWN_WINDOW_S: f64 = 3.0;
const MAYHEM_START_SHOP_S: f64 = 20.0;

/// Inventory changes can happen in combat. Only a buy phase can expand the panel automatically.
pub(crate) fn auto_open(now: &Match, respawned_at: Option<f64>) -> bool {
    if let Some(arena) = &now.arena {
        return arena.phase == crate::arena::Phase::Preparation;
    }
    now.is_dead
        || now.clock < MAYHEM_START_SHOP_S
        || respawned_at.is_some_and(|at| (0.0..RESPAWN_WINDOW_S).contains(&(now.clock - at)))
}

/// The item view for the current screen: the full panel while the player can buy (the opening
/// picker, the start of the match, dead), its bar otherwise.
pub fn display_state(now: &Match, opening_build: bool) -> DisplayState {
    if let Some(arena) = &now.arena {
        return match arena.phase {
            crate::arena::Phase::Preparation => DisplayState::Shop,
            crate::arena::Phase::Combat | crate::arena::Phase::Unknown => DisplayState::Chip,
        };
    }
    if opening_build || now.is_dead || now.clock < MAYHEM_START_SHOP_S {
        DisplayState::Shop
    } else {
        DisplayState::Chip
    }
}

/// What a new analysis depends on: when it changes, the ranking is requested again. Live
/// stats count by whole points so a fraction of Armor does not resend every second, and gold
/// only matters (in 300-gold steps) from two Legendaries or a full build, for the sell/swap
/// advisor.
#[derive(Debug, Clone, PartialEq)]
pub struct AnalysisInputs {
    mode: GameMode,
    alias: String,
    items: Vec<u32>,
    crit: Option<f64>,
    mayhem: Option<MayhemInputs>,
}

#[derive(Debug, Clone, PartialEq)]
struct MayhemInputs {
    enemies: Option<Vec<Other>>,
    allies: Option<Vec<Other>>,
    stats: Option<[i64; 3]>,
    gold_step: i64,
}

const FULL_BUILD_ITEMS: usize = 5;
const GOLD_STEP: f64 = 300.0;

impl AnalysisInputs {
    /// Gold counts once the backend may suggest selling a Legendary, since whether the swap is
    /// affordable is part of the answer: from the first one, because a sole Legendary may clash
    /// with an augment or an ally's buff. `catalog` tells the Legendaries apart; without it gold
    /// counts from a full build only.
    pub fn of(m: &Match, catalog: Option<&LiveMapping>) -> Self {
        // Truncation toward zero as Python's `int()`; game values are small and non-negative.
        let whole = |v: f64| v.trunc() as i64;
        let mayhem = (m.mode == GameMode::AramMayhem).then(|| MayhemInputs {
            enemies: m.enemies.clone(),
            allies: m.allies.clone(),
            stats: m.stats.map(|s| [whole(s.armor), whole(s.magic_resist), whole(s.max_health)]),
            gold_step: if m.items.len() >= FULL_BUILD_ITEMS || catalog.is_some_and(|c| !m.legendaries(c).is_empty()) {
                whole((m.gold / GOLD_STEP).floor())
            } else {
                0
            },
        });
        Self { mode: m.mode, alias: m.alias.clone(), items: m.items.clone(), crit: m.crit, mayhem }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(clock: f64) -> Match {
        Match {
            mode: GameMode::AramMayhem,
            arena: None,
            called: std::collections::BTreeMap::new(),
            alias: "jinx".into(),
            champion: "Jinx".into(),
            items: vec![1055],
            crit: None,
            clock,
            is_dead: false,
            gold: 500.0,
            enemies: None,
            allies: None,
            stats: None,
        }
    }

    #[test]
    fn mayhem_window_ignores_a_clock_that_went_backwards() {
        assert!(!auto_open(&at(495.0), Some(500.0)));
    }

    #[test]
    fn display_state_table() {
        let mayhem = at(300.0);
        use DisplayState::*;
        assert_eq!(display_state(&mayhem, true), Shop, "opening picker");
        assert_eq!(display_state(&mayhem, false), Chip);
        assert_eq!(display_state(&at(19.0), false), Shop, "the start of the match");
        assert_eq!(display_state(&Match { is_dead: true, ..mayhem.clone() }, false), Shop);
    }

    #[test]
    fn analysis_inputs_ignore_noise_but_see_real_changes() {
        let mut a = at(100.0);
        a.stats =
            Some(crate::api::PlayerStats { armor: 60.2, magic_resist: 40.0, max_health: 2000.0, basic_attack: None });
        let mut b = a.clone();
        b.clock = 101.0;
        b.stats =
            Some(crate::api::PlayerStats { armor: 60.9, magic_resist: 40.0, max_health: 2000.0, basic_attack: None });
        assert_eq!(AnalysisInputs::of(&a, None), AnalysisInputs::of(&b, None), "clock and armor fractions");
        b.gold = 5000.0;
        assert_eq!(AnalysisInputs::of(&a, None), AnalysisInputs::of(&b, None), "gold ignored before a full build");
        let catalog: LiveMapping = crate::testing::fixture("live_mapping_aram_mayhem");
        assert_eq!(AnalysisInputs::of(&a, Some(&catalog)), AnalysisInputs::of(&b, Some(&catalog)), "a Doran's only");
        // A sole Ardent Censer, duplicated by an ally: the backend's swap costs 660 gold net.
        a.items = vec![1055, 3504];
        b.items = a.items.clone();
        b.gold = 1000.0;
        a.gold = 500.0;
        assert_eq!(AnalysisInputs::of(&a, Some(&catalog)).mayhem.map(|m| m.gold_step), Some(1));
        assert_ne!(AnalysisInputs::of(&a, Some(&catalog)), AnalysisInputs::of(&b, Some(&catalog)), "one Legendary");
        a.items = vec![1, 2, 3, 4, 5];
        b.items = a.items.clone();
        assert_ne!(AnalysisInputs::of(&a, None), AnalysisInputs::of(&b, None), "gold steps count with 5 items");
        b.gold = 550.0;
        assert_eq!(AnalysisInputs::of(&a, None), AnalysisInputs::of(&b, None), "500 and 550 share the 300-gold step");
        b.gold = 600.0;
        assert_ne!(AnalysisInputs::of(&a, None), AnalysisInputs::of(&b, None), "600 starts the next step");
        let ally = |items: Vec<u32>| Some(vec![Other { alias: "lux".into(), items }]);
        a.allies = ally(vec![3802]);
        b = a.clone();
        b.allies = ally(vec![3802, 6653]);
        assert_ne!(
            AnalysisInputs::of(&a, None),
            AnalysisInputs::of(&b, None),
            "an ally's purchase changes the synergy"
        );
    }
}
