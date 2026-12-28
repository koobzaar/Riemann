//! What to buy between two rounds, and the strip of the fight.

use super::{
    super::{
        against::shares,
        gold::{self, whole},
        panel::{Anvils, Body, Hero, Main, PanelView, Rival, Rivals, SaleView, Step, Steps, Strip, Tile, Tiles, Track},
        piece::{Piece, Place, Slot},
        price::Price,
        why::WhyCard,
    },
    Arena,
};
use crate::{analysis::MAX_ITEMS, arena::Choice, i18n::Sign, why::Tone};

/// The anvil that lets the Shardholder shard roll.
const SHARDHOLDER_ANVIL: u32 = 10;

/// What the panel leads with.
#[derive(Clone, Copy)]
enum Lead<'a> {
    Anvils,
    Swap {
        sell: &'a str,
        buy: &'a Choice,
    },
    Buy(&'a Choice),
    /// No shop to rank, as in combat: the next item of the winning build, without a number.
    Route(&'a str),
    Nothing,
}

impl<'a> Lead<'a> {
    /// The item to buy.
    fn item(self) -> Option<&'a str> {
        match self {
            Self::Buy(buy) | Self::Swap { buy, .. } => Some(&buy.id),
            Self::Route(id) => Some(id),
            Self::Anvils | Self::Nothing => None,
        }
    }
}

impl<'a> Arena<'a> {
    fn lead(&self) -> Lead<'a> {
        let decision = &self.data.decision;
        if decision.run.active {
            return Lead::Anvils;
        }
        if let Some(buy) = &decision.swap
            && let Some(sell) = &buy.sell
        {
            return Lead::Swap { sell, buy };
        }
        if let Some(buy) = decision.next_buy.as_ref().or(decision.shop.first()) {
            return Lead::Buy(buy);
        }
        self.missing().first().map_or(Lead::Nothing, |id| Lead::Route(id))
    }

    /// What an exchange costs once the old item is sold.
    fn after_sale(&self, buy: &Choice) -> Option<Price> {
        self.pen.price(&buy.id, Some(buy.cost.saturating_sub(buy.refund)))
    }

    fn cost(&self, buy: &Choice) -> Option<Price> {
        self.pen.price(&buy.id, Some(buy.cost))
    }

    fn next(&self, piece: Piece, cost: Option<Price>) -> Slot {
        Slot { piece: Some(piece), place: Place::Next, ring: gold::ring(cost, self.around.gold), coin: None }
    }

    pub(super) fn panel(&self) -> PanelView {
        let l = self.pen.l;
        let decision = &self.data.decision;
        // A route without results is of the items that the champion's players buy the most.
        let winning = decision.route.as_ref().is_some_and(|route| route.top4.is_some());
        let key = if winning && !decision.run.active { "arena.route" } else { "arena.title" };
        let title = l.t(key).to_owned();
        if self.around.minimized {
            let body = Body::Strip(Box::new(self.strip()));
            return PanelView::folded(title, body);
        }
        let mut why: Vec<WhyCard> = Vec::new();
        let swap = decision.swap.iter();
        for choice in swap.chain(&decision.next_buy).chain(&decision.shop).chain(&decision.boots).chain(self.hoped()) {
            if !why.iter().any(|card| card.piece.id == choice.id) {
                why.push(self.why(choice));
            }
        }
        PanelView {
            title,
            switch_build: None,
            body: Body::Track(Box::new(self.track())),
            details: l.t("panel.details").to_owned(),
            why,
            against: Some(self.against()),
        }
    }

    fn strip(&self) -> Strip {
        let l = self.pen.l;
        let decision = &self.data.decision;
        let threat = &decision.threat;
        let gold = self.around.gold;
        let deals = shares(&[("defense.physical", threat.physical), ("defense.magic", threat.magic)], self.pen);
        let most = deals.into_iter().max_by_key(|share| share.percent);
        let (slot, title, cost, chip) = match self.lead() {
            Lead::Anvils => (
                None,
                l.t("arena.anvils").to_owned(),
                Some(Price::plain(decision.run.anvil_cost)),
                Some((l.t("arena.bought").to_owned(), whole(l, decision.run.purchased_anvils))),
            ),
            Lead::Swap { buy, .. } => {
                let piece = self.piece(buy);
                let cost = self.after_sale(buy);
                (Some(piece.clone()), piece.name, cost, None)
            }
            Lead::Buy(buy) => {
                let piece = self.piece(buy);
                (Some(piece.clone()), piece.name, self.cost(buy), None)
            }
            Lead::Route(id) => {
                let piece = self.pen.item(id);
                (Some(piece.clone()), piece.name, self.price(id), None)
            }
            Lead::Nothing => (None, l.t(self.nothing()).to_owned(), None, None),
        };
        let line = gold::line(cost, gold, l);
        Strip {
            slot: slot.map(|piece| self.next(piece, cost)),
            title,
            ready: line.as_ref().is_some_and(|line| line.ready),
            detail: line.map(|line| line.text).unwrap_or_default(),
            chip: chip.or_else(|| most.map(|share| (share.label, format!("{}%", share.percent)))),
            note: None,
        }
    }

    fn nothing(&self) -> &'static str {
        if self.mine().0.len() >= MAX_ITEMS - 1 { "panel.complete" } else { "panel.no_items" }
    }

    fn track(&self) -> Track {
        let l = self.pen.l;
        let decision = &self.data.decision;
        let lead = self.lead();
        let first = lead.item();
        // The item to save for leads; what the gold already buys comes under it.
        let (title, others) = if decision.next_buy.is_some() || decision.swap.is_some() {
            ("arena.affordable", decision.shop.as_slice())
        } else {
            ("panel.or", decision.shop.get(1..).unwrap_or_default())
        };
        let later: Vec<Step> = self
            .missing()
            .into_iter()
            .filter(|id| Some(*id) != first && !others.iter().any(|choice| choice.id == *id))
            .map(|id| Step {
                piece: self.pen.item(id),
                coin: None,
                detail: self
                    .price(id)
                    .map(|price| l.tf("panel.price", &[("gold", &whole(l, price.left()))]))
                    .unwrap_or_default(),
            })
            .collect();
        let anvils = decision.run.active;
        Track {
            slots: self.slots(lead),
            record: decision.route.as_ref().filter(|_| !anvils).and_then(|route| {
                let rate = self.pen.percent(route.top4?);
                let games = whole(l, route.games);
                let place = route.avg_place.map(|place| l.number(place, 1, Sign::Negative));
                let args = [("rate", rate.as_str()), ("games", &games), ("place", place.as_deref().unwrap_or("—"))];
                Some(l.tf(if place.is_some() { "arena.build_record_place" } else { "arena.build_record" }, &args))
            }),
            notes: Vec::new(),
            first: None,
            main: self.main(lead),
            rivals: (!others.is_empty())
                .then(|| Rivals {
                    title: l.t(title).to_owned(),
                    axis: None,
                    rows: others.iter().map(|choice| self.rival(choice, first)).collect(),
                    pickable: false,
                })
                .into_iter()
                .chain(self.shards())
                .collect(),
            sales: Vec::new(),
            later: (!later.is_empty() && !anvils).then(|| Steps {
                title: l.t("panel.later").to_owned(),
                rows: later,
                pickable: false,
            }),
            boots: decision
                .boots
                .iter()
                .map(|choice| Step {
                    piece: self.piece(choice),
                    coin: None,
                    detail: self.record(choice).unwrap_or_else(|| self.reason(choice)),
                })
                .collect(),
            tiles: self.champion(),
            held: self.held(),
        }
    }

    fn main(&self, lead: Lead<'_>) -> Main {
        let l = self.pen.l;
        let run = &self.data.decision.run;
        let gold = self.around.gold;
        match lead {
            Lead::Anvils => {
                let done = run.purchased_anvils;
                let detail = if run.shardholder > 0.0 {
                    l.tf("arena.anvils_held", &[("bonus", &self.pen.percent(run.shardholder))])
                } else if run.eligible {
                    l.t("arena.anvils_eligible").to_owned()
                } else {
                    l.t("arena.anvils_target").to_owned()
                };
                Main::Anvils(Anvils {
                    title: l.t("arena.anvils").to_owned(),
                    text: l.tf("arena.anvils_text", &[("cost", &whole(l, run.anvil_cost))]),
                    done: done.min(SHARDHOLDER_ANVIL),
                    target: SHARDHOLDER_ANVIL,
                    count: l.tf(
                        if done > SHARDHOLDER_ANVIL { "arena.anvils_total" } else { "arena.anvils_count" },
                        &[("count", &whole(l, done))],
                    ),
                    detail,
                })
            }
            Lead::Swap { sell, buy } => {
                let (value, tone) = self.value(buy);
                let (sell, piece) = (self.pen.item(sell), self.piece(buy));
                let cost = self.after_sale(buy);
                Main::Sale(SaleView {
                    title: l.tf("panel.sell_and_buy", &[("sell", &sell.name), ("buy", &piece.name)]),
                    text: l.tf("arena.sale_text", &[("refund", &whole(l, buy.refund)), ("loss", &whole(l, buy.loss))]),
                    sell,
                    buy: self.next(piece, cost),
                    value,
                    tone,
                    gold: gold::line(cost, gold, l),
                })
            }
            Lead::Buy(buy) => {
                let (value, tone) = self.value(buy);
                let reason = self.reason(buy);
                Main::Buy(Hero {
                    slot: self.next(self.piece(buy), self.cost(buy)),
                    value,
                    tone,
                    unit: l.t(if buy.top4.is_some() { "arena.unit" } else { "arena.unit_power" }).to_owned(),
                    gold: gold::line(self.cost(buy), gold, l),
                    reason: match self.record(buy) {
                        Some(record) => format!("{reason}{}{record}{}", l.t("text.next"), l.t("text.end")),
                        None => format!("{reason}{}", l.t("text.end")),
                    },
                    tie: None,
                })
            }
            Lead::Route(id) => Main::Buy(Hero {
                slot: self.next(self.pen.item(id), self.price(id)),
                value: String::new(),
                tone: Tone::Zero,
                unit: String::new(),
                gold: gold::line(self.price(id), gold, l),
                reason: l.t("arena.next_of_route").to_owned(),
                tie: None,
            }),
            Lead::Nothing => Main::Rest { title: l.t(self.nothing()).to_owned(), text: String::new() },
        }
    }

    /// The items owned, the one to buy, the rest of the winning build, and the boots last.
    fn slots(&self, lead: Lead<'_>) -> Vec<Slot> {
        let (mine, my_boots) = self.mine();
        let plain = |piece: Piece, place| Slot { piece: Some(piece), place, ring: None, coin: None };
        let boots = my_boots
            .map(|id| plain(self.pen.item(id), Place::Owned))
            .or_else(|| self.data.decision.boots.as_ref().map(|choice| plain(self.piece(choice), Place::Later)));
        let sold = if let Lead::Swap { sell, .. } = lead { Some(sell) } else { None };
        let mut slots: Vec<Slot> = mine
            .iter()
            .map(|id| plain(self.pen.item(id), if sold == Some(*id) { Place::Out } else { Place::Owned }))
            .collect();
        let next = match lead {
            Lead::Buy(buy) => Some(self.next(self.piece(buy), self.cost(buy))),
            Lead::Route(id) => Some(self.next(self.pen.item(id), self.price(id))),
            Lead::Anvils | Lead::Swap { .. } | Lead::Nothing => None,
        };
        slots.extend(next);
        if !matches!(lead, Lead::Anvils) {
            let rest = self.missing().into_iter().filter(|id| lead.item() != Some(*id));
            slots.extend(rest.map(|id| plain(self.pen.item(id), Place::Later)));
        }
        slots.resize(MAX_ITEMS - usize::from(boots.is_some()), Slot::EMPTY);
        slots.extend(boots);
        slots
    }

    fn rival(&self, choice: &Choice, first: Option<&str>) -> Rival {
        let l = self.pen.l;
        let (value, tone) = self.value(choice);
        let components = first.and_then(|first| self.pen.names.mapping.item_components.get(first));
        let grows = first.filter(|_| components.is_some_and(|parts| parts.contains(&choice.id)));
        Rival {
            piece: self.piece(choice),
            coin: None,
            detail: match grows {
                Some(first) => l.tf("arena.grows_into", &[("item", &self.pen.item(first).name)]),
                None => choice.rate.map_or_else(
                    || self.reason(choice),
                    |rate| l.tf("arena.rate", &[("rate", &self.pen.percent(rate))]),
                ),
            },
            value,
            unit: String::new(),
            tone,
            spread: None,
        }
    }

    /// How the champion does in Arena.
    fn champion(&self) -> Option<Tiles> {
        let (l, pen) = (self.pen.l, self.pen);
        let stats = self.data.decision.champion.as_ref()?;
        let me = self.me?;
        let tile = |key: &str, value: String| Tile { label: l.t(key).to_owned(), value, best: false };
        Some(Tiles {
            title: l.tf("arena.champion", &[("name", &pen.champion(&me.champion, &me.champion).name)]),
            tiles: vec![
                tile("arena.top4", pen.percent(stats.top4)),
                tile("arena.first", pen.percent(stats.first_place)),
                tile("arena.place", l.number(stats.avg_place, 1, Sign::Negative)),
            ],
            text: l
                .tf("arena.picked_and_banned", &[("pick", &pen.percent(stats.pick)), ("ban", &pen.percent(stats.ban))]),
        })
    }
}
