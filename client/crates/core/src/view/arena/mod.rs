//! Arena: the panel and the badges of ARAM: Mayhem, fed by the Arena evaluator. Its estimates are
//! points of top 4: a card against an average one, an item against not buying it.

mod foes;
mod offer;
mod shard;
mod shop;
mod why;

use super::{
    Around, DesignRect, View,
    gold::whole,
    panel::Held,
    piece::{Pen, Piece, Shape, named},
    price::Price,
};
use crate::{
    api::ItemClass,
    arena::{Action, Choice, Kind, Player, ResultData, board},
    why::{Points, Tone},
};

struct Arena<'a> {
    data: &'a ResultData,
    me: Option<&'a Player>,
    around: Around,
    pen: Pen<'a>,
}

/// `cards`: where the offered cards of the decision still are.
pub(super) fn compose(data: &ResultData, cards: &[Option<DesignRect>], around: Around, pen: Pen<'_>, view: &mut View) {
    let me = data.request.players.get(data.request.active_index);
    let arena = Arena { data, me, around, pen };
    if arena.over() {
        return;
    }
    if cards.is_empty() {
        view.panel = Some(arena.panel());
    } else if data.decision.kind.is_some() && !data.decision.event && cards.iter().any(Option::is_some) {
        view.badges = arena.badges(cards);
        view.offer = Some(arena.offer(cards));
    }
}

impl<'a> Arena<'a> {
    /// The player's team is out, or there is nobody left to face.
    fn over(&self) -> bool {
        let threat = &self.data.decision.threat;
        let team = self.me.and_then(|me| me.team.as_ref());
        team.and_then(|team| self.data.request.team_health.get(team)) == Some(&0)
            || threat.weights.is_empty() && !threat.uncertain
    }

    fn piece(&self, choice: &Choice) -> Piece {
        let mapping = self.pen.names.mapping;
        let drawn = match self.data.decision.kind {
            Some(Kind::Augment) => self.pen.augment(&choice.id),
            Some(Kind::Legendary | Kind::Prismatic | Kind::Stat | Kind::Unreadable) | None => self.pen.item(&choice.id),
        };
        let shard = matches!(choice.action, Action::Shard | Action::Shardholder);
        let icon = drawn.icon.filter(|_| !shard || mapping.item_icons.contains_key(&choice.id));
        let name = if choice.name.is_empty() { drawn.name } else { choice.name.clone() };
        named(&choice.id, name, icon, if shard { Shape::Glyph } else { drawn.shape })
    }

    /// The estimate in top-4 points, else the modeled power where the catalog has no calibration.
    fn estimate(&self, choice: &Choice) -> Option<Points> {
        Points::of(choice.top4.unwrap_or(choice.score) / 100.0)
    }

    fn value(&self, choice: &Choice) -> (String, Tone) {
        self.estimate(choice).map_or((String::new(), Tone::Zero), |points| (points.text(self.pen.l), points.tone()))
    }

    /// `62% de top 4 em 4.221 partidas`
    fn record(&self, choice: &Choice) -> Option<String> {
        let games = whole(self.pen.l, choice.games);
        Some(self.pen.l.tf("arena.record", &[("rate", &self.pen.percent(choice.rate?)), ("games", &games)]))
    }

    fn reason(&self, choice: &Choice) -> String {
        let l = self.pen.l;
        let threat = &self.data.decision.threat;
        let args = [("physical", self.pen.percent(threat.physical)), ("magic", self.pen.percent(threat.magic))];
        let key = format!("arena.reason.{}", choice.reason);
        let key = if l.lookup(&key).is_some() { key.as_str() } else { "arena.reason.utility" };
        l.tf(key, &args.each_ref().map(|(name, value)| (*name, value.as_str())))
    }

    /// The items of the player that take a slot of the build, and the boots.
    fn mine(&self) -> (Vec<&'a str>, Option<&'a str>) {
        let mapping = self.pen.names.mapping;
        let (mut items, mut boots) = (Vec::new(), None);
        for id in self.me.into_iter().flat_map(|me| &me.items).filter_map(|number| mapping.items.get(number)) {
            match mapping.class(id) {
                Some(ItemClass::Boots) => boots = Some(id.as_str()),
                Some(ItemClass::ShopLegendary | ItemClass::TransformedLegendary | ItemClass::Other) => {
                    items.push(id.as_str());
                }
                Some(ItemClass::Starter | ItemClass::Component | ItemClass::Consumable) | None => {}
            }
        }
        (items, boots)
    }

    /// What the winning build still lacks, in its order.
    fn missing(&self) -> Vec<&'a str> {
        let (mine, _) = self.mine();
        let route = self.data.decision.route.iter().flat_map(|route| &route.items);
        route.map(String::as_str).filter(|id| !mine.contains(id)).collect()
    }

    fn price(&self, id: &str) -> Option<Price> {
        self.pen.price(id, self.pen.names.mapping.item_prices.get(id).copied())
    }

    /// An augment held: every name while several share the icon.
    fn held_piece(&self, held: &board::Held) -> Piece {
        let names: Vec<String> = held.ids.iter().map(|id| self.pen.augment(id).name).collect();
        let icon = held.ids.first().and_then(|id| self.pen.augment(id).icon);
        named(&held.ids.join("/"), names.join(" / "), icon, Shape::Glyph)
    }

    fn leveled(&self, name: &str, level: u8) -> String {
        if level > 1 {
            self.pen.l.tf("arena.with_level", &[("name", name), ("level", &level.to_string())])
        } else {
            name.to_owned()
        }
    }

    fn held(&self) -> Option<Held> {
        let request = &self.data.request;
        let mut held: Vec<board::Held> =
            request.augments.iter().map(|(id, level)| board::Held { ids: vec![id.clone()], level: *level }).collect();
        let seen = self.me.and_then(|me| self.data.knowledge.held.get(&me.champion)).into_iter().flatten();
        let unsure: Vec<board::Held> = seen
            .filter(|held| held.only().is_none() && !held.ids.iter().any(|id| request.augments.contains_key(id)))
            .cloned()
            .collect();
        let note = (!unsure.is_empty()).then(|| self.pen.l.t("arena.hover_to_tell").to_owned());
        held.extend(unsure);
        if held.is_empty() {
            return None;
        }
        let pieces: Vec<(Piece, u8)> = held.iter().map(|held| (self.held_piece(held), held.level)).collect();
        let names: Vec<String> = pieces.iter().map(|(piece, level)| self.leveled(&piece.name, *level)).collect();
        Some(Held {
            text: self.pen.l.tf("offer.counts_with", &[("names", &self.pen.list(&names))]),
            pieces: pieces
                .into_iter()
                .map(|(piece, level)| (piece, if level > 1 { level.to_string() } else { String::new() }))
                .collect(),
            note,
        })
    }
}
