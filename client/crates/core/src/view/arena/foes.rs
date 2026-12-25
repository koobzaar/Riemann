//! The team to face next, or all that may come.

use super::{
    super::against::{Against, Alert, Foe, Penetration, shares},
    Arena,
};
use crate::{analysis::MAX_ITEMS, api::ItemClass, arena::Player, why::Tone};

/// From here on the evaluator asks for an item that cuts healing.
const HEALS_MUCH: f64 = 0.5;

impl Arena<'_> {
    pub(super) fn against(&self) -> Against {
        let (l, pen) = (self.pen.l, self.pen);
        let threat = &self.data.decision.threat;
        let next = threat.next_team.as_ref().and_then(|team| Some((team, *threat.weights.get(team)?)));
        let (title, sure) = match next {
            Some((_, weight)) if weight >= 0.995 => ("arena.next_team", l.t("arena.confirmed").to_owned()),
            Some((_, weight)) => ("arena.next_team", l.tf("arena.likely", &[("chance", &pen.percent(weight))])),
            None => {
                let count = threat.weights.len().to_string();
                ("arena.any_team", l.tf("arena.possible_teams", &[("count", &count)]))
            }
        };
        let players = self.data.request.players.iter();
        Against {
            title: l.t(title).to_owned(),
            sure,
            faces: Vec::new(),
            foes: players
                .filter(|player| next.is_some_and(|(team, _)| player.team.as_ref() == Some(team)))
                .map(|player| self.foe(player))
                .collect(),
            mix: shares(
                &[
                    ("defense.physical", threat.physical),
                    ("defense.magic", threat.magic),
                    ("defense.true", threat.true_damage),
                ],
                pen,
            ),
            worth: Vec::new(),
            alerts: self.alerts(),
            note: threat.uncertain.then(|| l.t("arena.partial").to_owned()),
        }
    }

    fn foe(&self, player: &Player) -> Foe {
        let mapping = self.pen.names.mapping;
        let held = self.data.knowledge.held.get(&player.champion).into_iter().flatten();
        let names: Vec<String> = held.map(|held| self.leveled(&self.held_piece(held).name, held.level)).collect();
        let finished = |id: &&String| {
            !matches!(mapping.class(id), Some(ItemClass::Component | ItemClass::Consumable | ItemClass::Starter))
        };
        Foe {
            piece: self.pen.champion(&player.champion, &player.champion),
            detail: if names.is_empty() {
                self.pen.l.t("arena.none_seen").to_owned()
            } else {
                names.join(self.pen.l.t("text.comma"))
            },
            items: player
                .items
                .iter()
                .filter(|number| !mapping.non_build_items.contains(number))
                .filter_map(|number| mapping.items.get(number))
                .filter(finished)
                .take(MAX_ITEMS)
                .map(|id| self.pen.item(id))
                .collect(),
        }
    }

    fn alerts(&self) -> Vec<Alert> {
        let l = self.pen.l;
        let decision = &self.data.decision;
        let threat = &decision.threat;
        let mut alerts = Vec::new();
        let mut warn = |piece, title: &str, text: String| {
            alerts.push(Alert { piece, title: l.t(title).to_owned(), text, tone: Tone::Tie });
        };
        if threat.sustain >= HEALS_MUCH {
            let offered = decision.swap.iter().chain(&decision.next_buy).chain(&decision.shop).chain(&decision.boots);
            let answer = offered.filter(|choice| choice.reason == "anti_heal").map(|choice| self.piece(choice)).next();
            let text = match &answer {
                Some(item) => l.tf("arena.heals_much_item", &[("item", &item.name)]),
                None => l.t("arena.heals_much_text").to_owned(),
            };
            warn(answer, "arena.heals_much", text);
        }
        if threat.anti_heal > 0.0 {
            let text = l.tf("arena.cuts_healing_text", &[("share", &self.pen.percent(threat.anti_heal))]);
            warn(None, "arena.cuts_healing", text);
        }
        let pierces = Penetration {
            armor_share: threat.armor_pen_pct,
            lethality: threat.lethality,
            magic_share: threat.magic_pen_pct,
            magic_flat: threat.magic_pen_flat,
        };
        if let Some(parts) = pierces.parts(self.pen) {
            warn(None, "arena.pierces", self.pen.list(&parts));
        }
        alerts
    }
}
