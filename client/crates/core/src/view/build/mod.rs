//! The Build panel in ARAM: Mayhem.

mod notes;
mod picker;

use super::{
    Around, Lead, against, gold,
    panel::{Axis, Body, Hero, Main, PanelView, Rival, Rivals, SaleView, Step, Steps, Strip, Track},
    piece::{Pen, Place, Scale, Slot, of},
    price::Price,
    why::{self, WhyCard},
};
use crate::{
    analysis::{ItemRow, Items, MAX_ITEMS, Sale, TEAR_ID, TearState},
    api::SwapTrigger,
    why::Tone,
};

const RIVALS: usize = 3;
const LATER: usize = 3;

struct Panel<'a> {
    items: &'a Items,
    suggested: Option<&'a ItemRow>,
    lead: Lead<'a>,
    gold: u32,
    pen: Pen<'a>,
}

/// `items` has the player's choice first; `suggested` is as the backend ranks it.
pub(super) fn panel(items: &Items, suggested: &Items, lead: Lead<'_>, around: Around, pen: Pen<'_>) -> PanelView {
    let panel = Panel { items, suggested: suggested.shop.first(), lead, gold: around.gold, pen };
    let title = pen.l.t(panel.title()).to_owned();
    if around.minimized {
        let body = Body::Strip(Box::new(panel.strip(around.news)));
        return PanelView::folded(title, body);
    }
    PanelView {
        title,
        switch_build: panel.switch(around.released).map(|key| pen.l.t(key).to_owned()),
        body: panel.body(),
        details: pen.l.t("panel.details").to_owned(),
        why: panel.why(),
        against: panel.items.matchup.as_ref().map(|matchup| against::enemies(matchup, pen)),
    }
}

impl Items {
    /// The build in six slots: what is owned, then what is still to buy as `ahead` draws it, the
    /// boots last.
    pub(super) fn slots(&self, pen: Pen<'_>, ahead: impl Fn(&ItemRow) -> Slot) -> Vec<Slot> {
        let boots = match &self.owned_boots {
            Some(row) => Some(pen.slot(row, Place::Owned, None)),
            None if self.complete => None,
            None => self.boots.first().map(|row| pen.slot(row, Place::Later, None)),
        };
        let room = MAX_ITEMS - usize::from(boots.is_some());
        let draw = |row: &ItemRow| if row.owned { pen.slot(row, Place::Owned, None) } else { ahead(row) };
        let mut slots: Vec<Slot> = self.path.iter().take(room).map(draw).collect();
        slots.resize(room, Slot::EMPTY);
        slots.extend(boots);
        slots
    }
}

impl Panel<'_> {
    fn title(&self) -> &'static str {
        let items = self.items;
        if !items.builds.is_empty() {
            "panel.title.pick"
        } else if items.complete {
            "panel.title.complete"
        } else if items.selected_build.is_some() {
            "panel.title.yours"
        } else if items.post_core {
            "panel.title.after_core"
        } else {
            "panel.title.suggested"
        }
    }

    /// What the button beside the tab does, as a locale key.
    fn switch(&self, released: bool) -> Option<&'static str> {
        let items = self.items;
        if items.selected_build.is_none() {
            return (released && items.builds.is_empty() && !items.complete).then_some("panel.restore_build");
        }
        Some(if items.path.iter().any(|item| item.owned) { "panel.release_build" } else { "panel.switch_build" })
    }

    fn next(&self) -> Option<&ItemRow> {
        self.items.shop.first().filter(|_| !self.items.complete)
    }

    fn price(&self, row: &ItemRow) -> Option<Price> {
        self.pen.price(&row.id, row.price)
    }

    fn slot(&self, row: &ItemRow) -> Slot {
        self.pen.slot(row, Place::Next, gold::ring(self.price(row), self.gold))
    }

    fn body(&self) -> Body {
        let items = self.items;
        if !items.builds.is_empty() {
            return Body::Picker(Box::new(self.picker()));
        }
        if items.shop.is_empty() && !items.complete && items.sales.is_empty() {
            return Body::Empty { text: self.pen.l.t("panel.no_items").to_owned() };
        }
        Body::Track(Box::new(self.track()))
    }

    fn strip(&self, news: bool) -> Strip {
        let l = self.pen.l;
        let note = self.swapped().filter(|_| news);
        let chip = self.items.matchup.as_ref().and_then(|matchup| against::chip(matchup, self.pen));
        let strip = |slot, title: String, detail: String, ready| Strip { slot, title, detail, ready, chip, note };
        if !self.items.builds.is_empty() {
            let count = self.items.builds.len().to_string();
            let first = self.items.builds.first().and_then(|build| build.items.first());
            let slot = first.map(|row| self.pen.slot(row, Place::Next, None));
            return strip(slot, l.t("panel.pick").to_owned(), l.tf("panel.options", &[("count", &count)]), false);
        }
        if let Some(first) = self.tear() {
            let cost = first.slot.ring;
            return strip(Some(first.slot), first.name, first.text, cost == Some(100));
        }
        if let Some(next) = self.next() {
            let line = gold::line(self.price(next), self.gold, l);
            let ready = line.as_ref().is_some_and(|line| line.ready);
            let gain = || next.scored.as_ref().map(|scored| l.tf("panel.gain", &[("value", &scored.gain.text(l))]));
            let detail = line.map(|line| line.text).or_else(gain).unwrap_or_default();
            return strip(Some(self.slot(next)), next.name.clone(), detail, ready);
        }
        if let Some(sale) = self.items.sales.first().map(|sale| self.sale(sale)) {
            let ready = sale.gold.as_ref().is_some_and(|gold| gold.ready);
            return strip(Some(sale.buy), sale.title, sale.gold.map(|gold| gold.text).unwrap_or_default(), ready);
        }
        let key = if self.items.complete { "panel.complete" } else { "panel.no_items" };
        strip(None, l.t(key).to_owned(), String::new(), false)
    }

    fn track(&self) -> Track {
        let l = self.pen.l;
        let items = self.items;
        let next = self.next();
        let mut sales: Vec<SaleView> = items.sales.iter().map(|sale| self.sale(sale)).collect();
        let main = match next {
            Some(next) => Main::Buy(self.hero(next)),
            None if sales.is_empty() => {
                Main::Rest { title: l.t("panel.complete").to_owned(), text: l.t("panel.nothing_better").to_owned() }
            }
            None => Main::Sale(sales.remove(0)),
        };
        let rivals: Vec<&ItemRow> = items.shop.iter().skip(1).filter(|row| row.scored.is_some()).take(RIVALS).collect();
        let rival = |row: &ItemRow| rivals.iter().any(|rival| rival.id == row.id);
        // The rest of a build the player follows is both what else to buy now and what comes later.
        let said = |row: &ItemRow| items.selected_build.is_some() && rival(row);
        let later: Vec<&ItemRow> = items
            .path
            .iter()
            .filter(|row| !row.owned && next.is_some_and(|next| next.id != row.id) && !said(row))
            .take(LATER)
            .collect();
        let new = later.iter().any(|row| !rival(row));
        Track {
            slots: self.slots(),
            record: None,
            notes: self.notes(),
            first: self.tear(),
            main,
            rivals: if next.is_some() && !rivals.is_empty() { vec![self.rivals(&rivals)] } else { Vec::new() },
            sales,
            later: new.then(|| Steps {
                title: l.t("panel.later").to_owned(),
                rows: later.into_iter().map(|row| self.step(row, self.later_detail(row))).collect(),
                pickable: true,
            }),
            boots: self.boots(),
            tiles: items.matchup.as_ref().map(|matchup| against::defense(matchup, self.pen)),
            held: None,
        }
    }

    /// The build in six slots: what is owned, what comes next and later, the boots last.
    fn slots(&self) -> Vec<Slot> {
        let next = self.next().map(|row| row.id.as_str());
        let mut slots = self.items.slots(self.pen, |row| {
            if next == Some(row.id.as_str()) { self.slot(row) } else { self.pen.slot(row, Place::Later, None) }
        });
        // With nothing left to buy, the sale is what the panel leads with.
        if let Some(sale) = self.items.sales.first().filter(|_| next.is_none()) {
            let sold = |slot: &&mut Slot| slot.piece.as_ref().is_some_and(|piece| piece.id == sale.sell.id);
            slots.iter_mut().filter(sold).for_each(|slot| slot.place = Place::Out);
        }
        slots
    }

    fn hero(&self, row: &ItemRow) -> Hero {
        let l = self.pen.l;
        let scored = row.scored.as_ref();
        Hero {
            slot: self.slot(row),
            value: scored.map(|scored| scored.gain.text(l)).unwrap_or_default(),
            tone: scored.map_or(Tone::Zero, |scored| scored.gain.tone()),
            unit: l.t("panel.unit").to_owned(),
            gold: gold::line(self.price(row), self.gold, l),
            reason: self.reason(row),
            tie: row.tied_with.as_ref().map(|other| l.tf("panel.tied_with", &[("item", other)])),
        }
    }

    fn reason(&self, row: &ItemRow) -> String {
        let l = self.pen.l;
        if let Some(augment) = row.augment.as_deref().filter(|_| row.required) {
            return l.tf("panel.asked_by", &[("augment", &self.pen.augment(augment).name)]);
        }
        if row.tear == Some(TearState::Stacking) && self.items.bag.iter().any(|id| id == TEAR_ID) {
            return l.t("panel.uses_tear").to_owned();
        }
        let headline = row.scored.as_ref().and_then(|scored| why::headline(&scored.account, self.pen));
        if let Some((_, text)) = headline {
            return text;
        }
        let best = self.suggested.is_some_and(|best| best.id == row.id) && row.scored.is_some();
        if !row.reason.is_empty() {
            row.reason.clone()
        } else if self.items.selected_build.is_some() {
            l.t("panel.next_of_yours").to_owned()
        } else if best {
            l.t("panel.none_stands_out").to_owned()
        } else {
            String::new()
        }
    }

    fn rivals(&self, rows: &[&ItemRow]) -> Rivals {
        let l = self.pen.l;
        let best = self.next().and_then(|row| row.scored.as_ref()).map(|scored| scored.gain);
        let gains = rows.iter().filter_map(|row| row.scored.as_ref()).map(|scored| scored.gain);
        let scale = Scale::SHOP.holding(gains.chain(best));
        Rivals {
            title: l.t(if self.items.selected_build.is_some() { "panel.rest" } else { "panel.or" }).to_owned(),
            axis: best.map(|best| Axis { zero: scale.at(0.0), best: scale.at(best.value()), label: best.text(l) }),
            rows: rows.iter().map(|row| self.rival(row, scale)).collect(),
            pickable: true,
        }
    }

    fn rival(&self, row: &ItemRow, scale: Scale) -> Rival {
        let l = self.pen.l;
        let scored = row.scored.as_ref();
        Rival {
            piece: of(row),
            coin: self.pen.coin(row),
            detail: match scored {
                Some(scored) => scored.games.clone().unwrap_or_else(|| l.t("panel.no_games").to_owned()),
                None => row.reason.clone(),
            },
            value: scored.map(|scored| scored.gain.text(l)).unwrap_or_default(),
            unit: String::new(),
            tone: scored.map_or(Tone::Zero, |scored| scored.gain.tone()),
            spread: scored.map(|scored| scale.spread(scored.gain, scored.range)),
        }
    }

    fn step(&self, row: &ItemRow, detail: String) -> Step {
        Step { piece: of(row), coin: self.pen.coin(row), detail }
    }

    fn later_detail(&self, row: &ItemRow) -> String {
        let l = self.pen.l;
        match row.tear {
            Some(TearState::Waiting) => return l.t("panel.uses_second_tear").to_owned(),
            Some(TearState::Buy | TearState::Stacking) => return l.t("panel.uses_the_tear").to_owned(),
            None => {}
        }
        if let Some(augment) = &row.augment {
            return l.tf("panel.with", &[("name", &self.pen.augment(augment).name)]);
        }
        row.scored.as_ref().and_then(|scored| scored.games.clone()).unwrap_or_else(|| row.reason.clone())
    }

    /// The pair most players buy and the one this enemy team asks for.
    fn boots(&self) -> Vec<Step> {
        if self.items.complete || self.items.owned_boots.is_some() {
            return Vec::new();
        }
        let most = self.items.boots.first().map(|row| self.step(row, self.pen.l.t("panel.most_used").to_owned()));
        let matchup = self.items.matchup_boot.as_ref().map(|row| self.step(row, row.reason.clone()));
        most.into_iter().chain(matchup).collect()
    }

    fn sale(&self, sale: &Sale) -> SaleView {
        let l = self.pen.l;
        let names = [("sell", sale.sell.name.as_str()), ("buy", sale.buy.name.as_str())];
        let text = match sale.trigger {
            SwapTrigger::FreeSlot => "panel.sale.free_slot",
            SwapTrigger::EarlySpike => "panel.sale.early_spike",
            SwapTrigger::AntiSynergy => "panel.sale.anti_synergy",
            SwapTrigger::FullBuildUpgrade | SwapTrigger::ContextShift => "panel.sale.upgrade",
        };
        SaleView {
            sell: of(&sale.sell),
            buy: self.slot(&sale.buy),
            value: sale.net.text(l),
            tone: sale.net.tone(),
            title: l.tf("panel.sell_and_buy", &names),
            text: l.tf(text, &names),
            gold: gold::line(self.price(&sale.buy), self.gold, l),
        }
    }

    /// A card for every item the panel names with a number of its own.
    fn why(&self) -> Vec<WhyCard> {
        let items = self.items;
        let mut cards: Vec<WhyCard> = Vec::new();
        let mut add = |card: WhyCard| {
            if !cards.iter().any(|seen| seen.piece.id == card.piece.id) {
                cards.push(card);
            }
        };
        let scored = |row: &ItemRow| {
            row.scored.as_ref().map(|scored| WhyCard::of(of(row), scored, row.tied_with.is_some(), self.pen))
        };
        if items.builds.is_empty() {
            self.next().and_then(scored).into_iter().for_each(&mut add);
            for sale in &items.sales {
                let games = sale.buy.scored.as_ref().and_then(|scored| scored.games.as_deref());
                add(WhyCard::account(of(&sale.buy), &sale.account, games, self.pen));
            }
        }
        let rest = items.shop.iter().chain(&items.path).chain(&items.boots).chain(&items.matchup_boot);
        rest.filter(|row| !row.owned).filter_map(scored).for_each(&mut add);
        cards
    }
}
