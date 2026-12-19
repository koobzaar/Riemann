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

pub const RESPAWN_WINDOW_S: f64 = 20.0;
pub const PURCHASE_WINDOW_S: f64 = 10.0;
/// Gold falling this much between two reads is a purchase.
pub const PURCHASE_GOLD_DROP: f64 = 300.0;
/// The opening (fountain) phase of a Mayhem match.
pub const OPENING_S: f64 = 60.0;
/// Mayhem: the Build panel stays open this long at the start, before the opening picker closes.
const MAYHEM_START_SHOP_S: f64 = 45.0;

/// The same items regardless of order (a swap between slots is not a purchase).
fn same_items(a: &[u32], b: &[u32]) -> bool {
    if a == b || a.len() != b.len() {
        return a == b;
    }
    let (mut a, mut b) = (a.to_vec(), b.to_vec());
    a.sort_unstable();
    b.sort_unstable();
    a == b
}

/// ARAM: Mayhem buys only at the fountain or dead: when the last respawn and purchase happened.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BuyWindow {
    pub respawned_at: Option<f64>,
    pub bought_at: Option<f64>,
}

impl BuyWindow {
    /// The window after a new read, and whether the Build panel opens now. Reads come at 1 Hz.
    pub fn advance(self, previous: Option<&Match>, now: &Match) -> (Self, bool) {
        let mut window = self;
        if let Some(previous) = previous {
            if previous.is_dead && !now.is_dead {
                window.respawned_at = Some(now.clock);
            }
            if !same_items(&now.items, &previous.items) || previous.gold - now.gold >= PURCHASE_GOLD_DROP {
                window.bought_at = Some(now.clock);
            }
        }
        let within = |start: Option<f64>, span: f64| start.is_some_and(|s| (0.0..=span).contains(&(now.clock - s)));
        let open = now.is_dead
            || now.clock < OPENING_S
            || within(window.respawned_at, RESPAWN_WINDOW_S)
            || within(window.bought_at, PURCHASE_WINDOW_S);
        (window, open)
    }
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
            alias: "jinx".into(),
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
    fn mayhem_panel_opens_at_respawn_and_purchase_and_closes_after() {
        let mut window = BuyWindow::default();
        let mut step = |prev: &Match, now: &Match| {
            let (next, open) = window.advance(Some(prev), now);
            window = next;
            open
        };
        let alive = at(200.0);
        let dead = Match { is_dead: true, ..at(201.0) };
        assert!(step(&alive, &dead), "dead: can buy");
        let respawn = at(230.0);
        assert!(step(&dead, &respawn));
        assert!(step(&respawn, &at(250.0)), "20 s after respawn: still open (inclusive)");
        assert!(!step(&at(250.0), &at(251.0)), "past the respawn window");
        // Reordering the inventory is not a purchase; a new item is.
        let two = Match { items: vec![1055, 1036], ..at(299.0) };
        let reordered = Match { items: vec![1036, 1055], ..at(300.0) };
        assert!(!step(&two, &reordered));
        let bought = Match { items: vec![1036, 1055, 1042], ..at(301.0) };
        assert!(step(&reordered, &bought));
        // So is a 300-gold drop with the same items (a component replaced a stack).
        let spent = Match { gold: 200.0, ..at(400.0) };
        assert!(step(&at(399.0), &spent));
        assert!(!step(&spent, &Match { gold: 200.0, ..at(411.0) }));
    }

    #[test]
    fn mayhem_window_ignores_a_clock_that_went_backwards() {
        // A reconnect can report an earlier clock: a purchase "in the future" never opens.
        let window = BuyWindow { respawned_at: None, bought_at: Some(500.0) };
        let (_, open) = window.advance(None, &at(495.0));
        assert!(!open);
    }

    #[test]
    fn display_state_table() {
        let mayhem = at(300.0);
        use DisplayState::*;
        assert_eq!(display_state(&mayhem, true), Shop, "opening picker");
        assert_eq!(display_state(&mayhem, false), Chip);
        assert_eq!(display_state(&at(44.0), false), Shop, "the start of the match");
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
