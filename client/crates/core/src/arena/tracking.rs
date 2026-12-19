//! State only the client can maintain, scoped to one match.
use super::{
    Action, Choice, Decision, Kind, Phase, Request,
    hud::{Hud, Knowledge},
};
use riemann_vision::{Details, Offer, board::Board};
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq)]
pub struct Input {
    pub(crate) hud: Option<Arc<Hud>>,
    pub(crate) board: Option<Arc<Board>>,
    pub(crate) knowledge: Knowledge,
    pub(crate) details: Vec<Arc<Details>>,
}

#[derive(Debug, Clone)]
pub struct ResultData {
    pub request: Request,
    pub decision: Decision,
    pub(crate) knowledge: Knowledge,
}

/// A press on a card that leaves every card in place this long picked nothing.
const PICK_S: f64 = 2.0;

/// The player's last press on an offered card.
#[derive(Debug)]
pub(crate) struct Press {
    pub index: usize,
    /// The card's identity on screen.
    pub card: u64,
    /// What the recommendation shown said of it, if one was there.
    pub choice: Option<Choice>,
    /// Else the augment its title resolved to since.
    pub named: Option<String>,
    pub at: f64,
}

#[derive(Default, Debug)]
pub(crate) struct Tracker {
    hud: Option<Arc<Hud>>,
    dirty: bool,
    /// A new reading of the standings waits for the running analysis.
    due: bool,
    board: Option<Arc<Board>>,
    /// The scoreboard read was not learned from yet.
    board_dirty: bool,
    /// It came while an analysis ran, which says nothing of it.
    board_due: bool,
    knowledge: Knowledge,
    spent_at: Option<f64>,
    last_stat: Option<f64>,
    stat_paid: bool,
    last_live: Option<(u32, Phase)>,
    press: Option<Press>,
    anvil_cost: Option<u32>,
}

impl Tracker {
    pub fn observe(&mut self, current: &mut Request, previous: Option<&Request>, clock: f64) {
        let me = &current.players[current.active_index];
        let seen = &mut current.history.seen_items;
        for &item in &me.items {
            if seen.len() < 256 && !seen.contains(&item) {
                seen.push(item);
            }
        }
        let live_changed =
            self.last_live.replace((current.round, current.phase)) != Some((current.round, current.phase));
        if me.items.contains(&220000)
            && previous.is_none_or(|p| !p.players[p.active_index].items.contains(&220000))
            && current.history.purchased_anvils == 0
        {
            self.spent_at = Some(clock);
        }
        let Some(prev) = previous else {
            return;
        };
        self.knowledge.assign(current);
        let mut history = prev.history.clone();
        history.shop_purchase |= current.history.shop_purchase;
        for &item in &current.history.seen_items {
            if history.seen_items.len() < 256 && !history.seen_items.contains(&item) {
                history.seen_items.push(item);
            }
        }
        // A gold delta by itself could be juice. Require a recognized stat modal as well.
        let paid = prev.gold - current.gold;
        let cost = f64::from(self.anvil_cost.unwrap_or(750));
        if current.history.purchased_anvils > history.purchased_anvils {
            history.purchased_anvils = current.history.purchased_anvils;
            self.spent_at = None;
            self.stat_paid = true;
        } else if (paid - cost).abs() <= 12.0 || (paid - 750.0).abs() <= 12.0 {
            self.spent_at = Some(clock);
        }
        current.history = history;
        current.locale = prev.locale;
        current.augments.clone_from(&prev.augments);
        current.offer.clone_from(&prev.offer);
        for (team, hp) in &prev.team_health {
            if *hp == 0 || !current.team_health.contains_key(team) {
                current.team_health.insert(team.clone(), *hp);
            }
        }
        current.round = current.round.max(prev.round);
        if current.round == prev.round {
            if current.phase == Phase::Unknown || !live_changed {
                current.phase = prev.phase;
            }
            if current.phase == prev.phase
                && prev.next_team.as_ref().is_none_or(|key| current.team_health.get(key) != Some(&0))
            {
                current.next_team.clone_from(&prev.next_team);
            }
        }
        if !self.stat_paid && self.last_stat.is_some_and(|t| (0.0..=2.0).contains(&(clock - t))) {
            self.payment(current, clock);
        }
    }

    fn payment(&mut self, req: &mut Request, clock: f64) {
        if self.spent_at.take().is_some_and(|t| (0.0..=2.0).contains(&(clock - t))) {
            req.history.purchased_anvils = (req.history.purchased_anvils + 1).min(10_000);
            self.stat_paid = true;
            self.last_stat = None;
        }
    }

    pub fn screen(&mut self, hud: Arc<Hud>) {
        if self.hud.as_ref() != Some(&hud) {
            self.hud = Some(hud);
            self.dirty = true;
            self.due = true;
        }
    }

    /// The scoreboard is open. It shows what each player holds now, so it decides over picks
    /// and swaps followed until here.
    pub fn board(&mut self, board: Arc<Board>) {
        if self.board.as_ref() != Some(&board) {
            self.board = Some(board);
            self.board_due = true;
            self.due = true;
        }
    }

    /// The scoreboard covers the cards: an augment pressed just before shows on it.
    pub fn board_opened(&mut self) {
        self.press.take_if(|p| p.choice.as_ref().is_none_or(|c| matches!(c.action, Action::New | Action::Upgrade)));
    }

    /// Opened again, even with the same content, it is read again.
    pub fn board_closed(&mut self) {
        if !self.board_dirty && !self.board_due {
            self.board = None;
        }
    }

    /// Whether the new standings ask for an analysis now. They change behind the cards as often
    /// as they are read: dropping the running analysis each time could leave none to finish.
    pub fn standings_due(&mut self, running: bool) -> bool {
        let due = self.due && !running;
        if due {
            self.due = false;
            self.dirty = true;
            self.board_dirty |= std::mem::take(&mut self.board_due);
        }
        due
    }

    pub fn input(&self, offer: Option<&Offer>) -> Box<Input> {
        Box::new(Input {
            hud: self.hud.clone().filter(|_| self.dirty),
            board: self.board.clone().filter(|_| self.board_dirty),
            knowledge: self.knowledge.clone(),
            details: offer.iter().flat_map(|o| o.cards.iter().filter_map(|c| c.details.clone())).collect(),
        })
    }

    pub fn learn(&mut self, result: &ResultData, current: &mut Request, clock: f64) -> bool {
        self.knowledge.clone_from(&result.knowledge);
        self.dirty = false;
        self.board_dirty = false;
        self.anvil_cost = Some(result.decision.run.anvil_cost);
        current.clone_from(&result.request);
        if result.decision.kind == Some(Kind::Stat) && !self.stat_paid {
            self.last_stat = Some(clock);
            self.payment(current, clock);
        }
        current.history.purchased_anvils != result.request.history.purchased_anvils
    }

    pub fn pressed(&mut self, press: Press) {
        self.press = Some(press);
    }

    /// The card pressed, when its recommendation was not there yet.
    pub fn unnamed(&self) -> Option<u64> {
        self.press.as_ref().filter(|p| p.choice.is_none() && p.named.is_none()).map(|p| p.card)
    }

    pub fn name(&mut self, augment: String) {
        if let Some(press) = &mut self.press {
            press.named = Some(augment);
        }
    }

    /// The offer changed. A press on a card that was replaced picked nothing.
    pub fn changed(&mut self, req: &mut Request, offer: Option<&Offer>) {
        req.offer = None;
        self.stat_paid = false;
        if let Some(offer) = offer {
            self.press.take_if(|p| offer.cards.get(p.index).is_none_or(|card| card.fingerprint() != p.card));
        }
    }

    /// Every card is still up and readable: a press this old picked nothing.
    pub fn standing(&mut self, now: f64) {
        self.press.take_if(|p| now - p.at > PICK_S);
    }

    /// The panel closed: the card pressed last was picked. A reroll or hover is not a pick.
    pub fn picked(&mut self, req: &mut Request, levels: impl Fn(&str) -> Option<u8>) -> bool {
        let Some(press) = self.press.take() else {
            return false;
        };
        // A scoreboard read before this pick does not have it.
        self.board = None;
        self.board_dirty = false;
        self.board_due = false;
        let Some(choice) = press.choice else {
            let Some((id, most)) = press.named.and_then(|id| levels(&id).map(|most| (id, most))) else {
                return false;
            };
            let level = req.augments.get(&id).map_or(1, |held| (held + 1).min(most));
            return hold(req, id, level);
        };
        match choice.action {
            Action::New | Action::Upgrade => return choice.level.is_some_and(|level| hold(req, choice.id, level)),
            Action::Shard => {
                req.history.shard_count = (req.history.shard_count + 1).min(10_000);
                for (key, value) in choice.stats {
                    *req.history.shard_stats.entry(key).or_default() += value;
                }
            }
            Action::Shardholder => {
                if let Some(bonus) = choice.bonus.filter(|b| (0.2..=0.8).contains(b)) {
                    req.history.shardholder = req.history.shardholder.max(bonus);
                }
            }
            Action::Item | Action::Buy | Action::Swap => return false,
        }
        true
    }
}

fn hold(req: &mut Request, id: String, level: u8) -> bool {
    let room = req.augments.len() < super::PICKS || req.augments.contains_key(&id);
    if room {
        req.augments.insert(id, level);
    }
    room
}
