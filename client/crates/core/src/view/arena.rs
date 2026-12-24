//! Arena: a badge over each offered card, as in ARAM: Mayhem, and a Build panel body with the
//! match context, the item to buy now, the observed build route, alternatives and boots.
//! Numbers are estimates from the same snapshot as the displayed decision; OP.GG's figures are
//! shown beside them, labelled, and never presented as the estimate.
use serde::Serialize;

use super::{
    DesignRect, PanelView,
    badge::BadgeView,
    footer::{Boots, Choice as FooterChoice},
    panel::{Body, Hero, Labeled, SwapRow},
    tile::{Step, Tile},
};
use crate::{
    analysis::{Evidence, Ledger},
    api::LiveMapping,
    arena::{Choice, Kind, Phase, ResultData, Threat, board::Held},
    i18n::{Locale, Sign},
    why::{Tone, WhyLine, WhySection, first_letter},
};

/// Below this gap between the two best estimates (top-4 points) the first place is a tie.
const TIE_POINTS: f64 = 0.5;
/// Rerolling the cards that lose is worth a line from this gain on.
const REROLL_POINTS: f64 = 1.0;
/// A card picked this often that trails its peers this much is a popular trap.
const TRAP_GAMES: u32 = 1000;
const TRAP_POINTS: f64 = -2.0;
const ALTERNATIVES: usize = 2;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Opponent {
    pub label: String,
    pub champions: Vec<Tile>,
    /// What the scoreboard showed of them.
    pub seen: Vec<Seen>,
}

/// A player and the augments it holds.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Seen {
    pub champion: Tile,
    pub augments: Vec<Tile>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Route {
    pub heading: (String, Tone),
    pub count: String,
    pub steps: Vec<Tile>,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ArenaBody {
    /// The champion's portrait and its OP.GG Arena line for the patch.
    pub champion: Option<Labeled>,
    pub phase: String,
    pub opponent: Option<Opponent>,
    pub mix: String,
    pub penetration: Option<String>,
    pub partial: Option<String>,
    pub run: Option<String>,
    pub notice: Option<String>,
    pub hero: Option<Hero>,
    pub route: Option<Route>,
    pub or_label: String,
    pub choices: Vec<FooterChoice>,
    pub boots: Boots,
    pub swap: Option<SwapRow>,
    pub augments_label: String,
    pub augments: Vec<Tile>,
    /// Asks for a tooltip when only an icon shared by several augments was seen.
    pub augments_note: Option<String>,
}

struct Context<'a> {
    catalog: &'a LiveMapping,
    l: Locale,
    champion: String,
}

impl Context<'_> {
    fn pct(&self, fraction: f64) -> String {
        self.l.number(fraction * 100.0, 0, Sign::Negative)
    }

    fn pp(&self, value: f64) -> String {
        self.l.tf("arena.pp", &[("value", &self.l.number(value, 1, Sign::Always))])
    }

    fn name(&self, kind: Option<Kind>, c: &Choice) -> String {
        if !c.name.is_empty() {
            return c.name.clone();
        }
        let locale = self.l.backend();
        if kind == Some(Kind::Augment) {
            self.catalog.augment_name(&c.id, locale)
        } else {
            self.catalog.item_name(&c.id, locale)
        }
    }

    fn icon(&self, kind: Option<Kind>, id: &str) -> Option<String> {
        match kind {
            Some(Kind::Augment) => self.catalog.augment_icons.get(id).cloned(),
            Some(Kind::Stat) => None,
            _ => self.catalog.item_icons.get(id).cloned(),
        }
    }

    fn tile(&self, id: &str, name: String, icon: Option<String>, reason: String) -> Tile {
        Tile {
            id: id.to_owned(),
            letter: first_letter(&name),
            name,
            reason,
            delta: None,
            icon,
            coin: false,
            step: None,
            ring: None,
            ledger: None,
        }
    }

    fn item(&self, id: &str) -> Tile {
        let name = self.catalog.item_name(id, self.l.backend());
        self.tile(id, name, self.catalog.item_icons.get(id).cloned(), String::new())
    }

    /// An augment held, its names while several share the icon. `slot` keeps ids apart.
    fn held(&self, slot: usize, held: &Held) -> Tile {
        let names: Vec<_> = held.ids.iter().map(|id| self.catalog.augment_name(id, self.l.backend())).collect();
        let name = names.join(" / ");
        let level = self.l.tf("arena.level", &[("level", &held.level.to_string())]);
        let icon = held.ids.first().and_then(|id| self.catalog.augment_icons.get(id).cloned());
        Tile {
            ledger: Some((name.clone(), Ledger { score: level.clone(), sections: Vec::new() })),
            ..self.tile(&format!("{slot}:{}", held.ids.join("/")), name, icon, level)
        }
    }

    fn reason(&self, c: &Choice, t: &Threat) -> String {
        let key = format!("arena.reason.{}", c.reason);
        if self.l.lookup(&key).is_none() {
            return self.l.t("arena.reason.utility").to_owned();
        }
        // Defensive reasons name the incoming damage that the stat answers.
        self.l.tf(
            &key,
            &[
                ("physical", &self.pct(t.physical)),
                ("magic", &self.pct(t.magic)),
                ("armor", &self.pct(t.armor_pen_pct)),
                ("lethality", &self.l.number(t.lethality, 0, Sign::Negative)),
                ("mr", &self.pct(t.magic_pen_pct)),
                ("flat", &self.l.number(t.magic_pen_flat, 0, Sign::Negative)),
            ],
        )
    }

    fn effect(&self, c: &Choice) -> Option<String> {
        let metric = |value: f64| self.l.number(value, 1, Sign::Always);
        (c.ehp_pct.abs() >= 0.05 || c.damage_pct.abs() >= 0.05)
            .then(|| self.l.tf("arena.gain", &[("ehp", &metric(c.ehp_pct)), ("damage", &metric(c.damage_pct))]))
    }

    /// The estimate in top-4 points, else the modeled power when the catalog has no calibration.
    fn estimate(&self, c: &Choice) -> (String, Tone) {
        let value = c.top4.unwrap_or(c.score);
        let text = if c.top4.is_some() {
            self.pp(value)
        } else {
            self.l.tf("arena.score", &[("score", &self.l.number(value, 1, Sign::Always))])
        };
        let tone = if value >= 0.05 {
            Tone::Up
        } else if value <= -0.05 {
            Tone::Down
        } else {
            Tone::Zero
        };
        (text, tone)
    }

    /// OP.GG's line for the choice: top-4 rate, games and, for items, average place.
    fn observed(&self, c: &Choice) -> Option<String> {
        let rate = c.rate?;
        let line = self.l.tf(
            "arena.observed_short",
            &[("rate", &self.pct(rate)), ("games", &self.l.number(f64::from(c.games), 0, Sign::Negative))],
        );
        Some(match c.avg_place {
            Some(place) => {
                format!("{line} · {}", self.l.tf("arena.place", &[("place", &self.l.number(place, 2, Sign::Negative))]))
            }
            None => line,
        })
    }

    fn ledger(&self, kind: Option<Kind>, c: &Choice, t: &Threat) -> (String, Ledger) {
        let l = self.l;
        let mut sections = Vec::new();
        if let Some(rate) = c.rate {
            let mut lines = vec![WhyLine::new(
                l.t("arena.ledger.games"),
                l.number(f64::from(c.games), 0, Sign::Negative),
                Tone::Plain,
            )];
            if let Some(place) = c.avg_place {
                lines.push(WhyLine::new(l.t("arena.ledger.place"), l.number(place, 2, Sign::Negative), Tone::Plain));
            }
            if let Some(first) = c.first_place {
                let value = format!("{}%", l.number(first * 100.0, 1, Sign::Negative));
                lines.push(WhyLine::new(l.t("arena.ledger.first"), value, Tone::Plain));
            }
            if let Some(observed) = c.observed {
                lines.push(WhyLine::new(l.t("arena.ledger.peers"), self.pp(observed), tone_of(observed)));
            }
            sections.push(WhySection {
                title: l.tf("arena.ledger.opgg", &[("champion", &self.champion)]),
                total: l.tf("arena.top4_rate", &[("rate", &self.pct(rate))]),
                lines,
            });
        }
        let metric = |value: f64| format!("{}%", l.number(value, 1, Sign::Always));
        let mut model = Vec::new();
        if c.ehp_pct.abs() >= 0.05 {
            model.push(WhyLine::new(l.t("arena.ledger.ehp"), metric(c.ehp_pct), tone_of(c.ehp_pct)));
        }
        if c.damage_pct.abs() >= 0.05 {
            model.push(WhyLine::new(l.t("arena.ledger.damage"), metric(c.damage_pct), tone_of(c.damage_pct)));
        }
        model.push(WhyLine::muted(self.reason(c, t)));
        let basis = match (c.basis.as_deref(), c.rate) {
            (Some("empirical"), _) => "arena.ledger.blend",
            // Shown, but kept out of the estimate: late legendaries are bought in games already won.
            (Some(_), Some(_)) => "arena.ledger.reference",
            (Some(_), None) => "arena.ledger.model_only",
            (None, _) => "arena.ledger.power",
        };
        model.push(WhyLine::muted(l.t(basis)));
        let (total, _) = self.estimate(c);
        sections.push(WhySection { title: l.t("arena.ledger.model").to_owned(), total: total.clone(), lines: model });
        (self.name(kind, c), Ledger { score: total, sections })
    }

    fn choice_tile(&self, kind: Option<Kind>, c: &Choice, t: &Threat) -> Tile {
        let name = self.name(kind, c);
        let reason = self.observed(c).unwrap_or_else(|| self.reason(c, t));
        Tile { ledger: Some(self.ledger(kind, c, t)), ..self.tile(&c.id, name, self.icon(kind, &c.id), reason) }
    }
}

fn tone_of(value: f64) -> Tone {
    if value >= 0.0 { Tone::Up } else { Tone::Down }
}

/// Badges over the offered cards and the panel; nothing once the player's team is out.
pub(super) fn compose(
    data: &ResultData,
    catalog: &LiveMapping,
    l: Locale,
    cards: &[Option<DesignRect>],
    minimized: bool,
    outdated: bool,
) -> (Vec<BadgeView>, Option<PanelView>) {
    let d = &data.decision;
    let req = &data.request;
    let t = &d.threat;
    let me = req.players.get(req.active_index);
    if me.and_then(|p| p.team.as_ref()).and_then(|key| req.team_health.get(key)) == Some(&0)
        || t.weights.is_empty() && !t.uncertain
    {
        return (Vec::new(), None);
    }
    let champion = me.map(|p| catalog.champion_names.get(&p.champion).cloned().unwrap_or_else(|| p.champion.clone()));
    let cx = Context { catalog, l, champion: champion.unwrap_or_default() };
    let badges = badges(&cx, data, cards, outdated);
    let body = (!minimized).then(|| Body::Arena(Box::new(body(&cx, data))));
    let hero = d.shop.first().or(d.next_buy.as_ref());
    let panel = PanelView {
        bar: l.t("arena.bar").to_owned(),
        minimized,
        preview: if minimized { hero.map(|c| Tile { ledger: None, ..cx.choice_tile(None, c, t) }) } else { None },
        switch_build: None,
        offline: None,
        body,
    };
    (badges, Some(panel))
}

fn badges(cx: &Context<'_>, data: &ResultData, cards: &[Option<DesignRect>], outdated: bool) -> Vec<BadgeView> {
    let d = &data.decision;
    let l = cx.l;
    let t = &d.threat;
    let kind = d.kind;
    // With a card unread, no other is the best, nor how far ahead is known.
    let partial = !d.unreadable.is_empty() || outdated;
    let second = d.ranked.get(1).filter(|_| !partial);
    let peak = d.ranked.iter().map(|c| c.damage_pct.abs()).fold(0.0, f64::max);
    d.ranked
        .iter()
        .enumerate()
        .filter_map(|(rank, c)| {
            let card = (*cards.get(c.index?)?)?;
            let first = rank == 0 && !d.reroll && !partial;
            let trap = c.basis.as_deref() == Some("empirical")
                && c.observed.is_some_and(|o| o <= TRAP_POINTS)
                && c.games >= TRAP_GAMES;
            let label = if trap {
                Some((l.t("ui.trap_aug").to_owned(), Tone::Down))
            } else if partial {
                None
            } else if first {
                Some((l.t("ui.best_aug").to_owned(), Tone::Gold))
            } else if rank == 0 {
                Some((l.t("arena.reroll_rank").to_owned(), Tone::Down))
            } else {
                let tone = if rank == 1 { Tone::Plain } else { Tone::Muted };
                Some((l.tf("ui.option", &[("rank", &(rank + 1).to_string())]), tone))
            };
            let close = rank == 0 && second.is_some_and(|s| c.score - s.score < TIE_POINTS);
            let (value, tone) = cx.estimate(c);
            let reason_tone = match c.reason.as_str() {
                "observed_high" => Tone::Up,
                "observed_low" => Tone::Down,
                _ => Tone::Plain,
            };
            let mut why = vec![WhyLine::new(cx.reason(c, t), "", reason_tone)];
            if let Some(effect) = cx.effect(c) {
                why.push(WhyLine::muted(effect));
            }
            match (c.basis.as_deref(), c.rate) {
                (Some("power"), None) => why.push(WhyLine::muted(l.t("arena.modeled"))),
                (Some("power"), Some(_)) => why.push(WhyLine::muted(l.t("arena.ledger.reference"))),
                _ => {}
            }
            let stats = c.rate.map(|rate| {
                let text = l.tf(
                    "arena.observed_badge",
                    &[("rate", &cx.pct(rate)), ("games", &l.number(f64::from(c.games), 0, Sign::Negative))],
                );
                (text, c.observed.map_or(Tone::Zero, tone_of))
            });
            // 95% interval of the observed points above the champion's most picked peers.
            let interval = match (c.rate, c.observed) {
                (Some(rate), Some(observed)) if c.games > 0 => {
                    let half = 196.0 * (rate * (1.0 - rate) / f64::from(c.games)).sqrt();
                    Some((observed - half, observed + half))
                }
                _ => None,
            };
            let evidence = Evidence {
                standing: Some(match c.rate {
                    Some(rate) => l.tf("arena.standing", &[("rate", &cx.pct(rate)), ("champion", &cx.champion)]),
                    None => l.t("arena.modeled").to_owned(),
                }),
                games: (c.games > 0).then(|| l.games(f64::from(c.games))),
                interval: interval.map(|(lo, hi)| {
                    l.tf(
                        "arena.interval",
                        &[("low", &l.number(lo, 1, Sign::Always)), ("high", &l.number(hi, 1, Sign::Always))],
                    )
                }),
                interval_bounds: interval,
                chance: Some(l.tf("arena.estimate_line", &[("value", &value)])),
                margin: if rank == 0 {
                    second.map(|s| {
                        l.tf("arena.margin", &[("value", &cx.pp(c.score - s.score)), ("name", &cx.name(kind, s))])
                    })
                } else {
                    None
                },
                item: None,
                // The bar fills by the damage gain, to a thousandth: enough for its width.
                power: (peak > 0.0).then(|| ((c.damage_pct * 10.0).round() / 1000.0, cx.effect(c).unwrap_or_default())),
                synergy_summary: None,
                synergies: Vec::new(),
                power_breakdown: Vec::new(),
            };
            Some(BadgeView {
                card,
                name: cx.name(kind, c),
                icon: cx.icon(kind, &c.id),
                evidence,
                first,
                power_ranked: false,
                trap,
                rank: label,
                close_call: close.then(|| format!("· {}", l.t("ui.tie"))),
                value: (value, if first { Tone::Bright } else { tone }),
                fill: None,
                stats,
                stats_label: Some(l.t("arena.top4").to_owned()),
                why,
            })
        })
        .collect()
}

fn body(cx: &Context<'_>, data: &ResultData) -> ArenaBody {
    let d = &data.decision;
    // An offer ranked card by card has its badges: the panel keeps the context and drops the
    // shop. It says so of the decision, not of the cards on screen, or it would be laid out
    // twice whenever an offer opens or closes.
    let offer = d.ranked.iter().any(|c| c.index.is_some());
    let req = &data.request;
    let t = &d.threat;
    let l = cx.l;
    let me = req.players.get(req.active_index);
    let champion = me.and_then(|p| {
        let stats = d.champion.as_ref()?;
        let label = l.tf(
            "arena.summary",
            &[
                ("top4", &cx.pct(stats.top4)),
                ("place", &l.number(stats.avg_place, 2, Sign::Negative)),
                ("first", &cx.pct(stats.first_place)),
            ],
        );
        let icon = cx.catalog.champion_icons.get(&p.champion).cloned();
        Some(Labeled { label, tile: cx.tile(&p.champion, cx.champion.clone(), icon, String::new()) })
    });
    let phase = l.t(match d.phase {
        Phase::Combat => "arena.combat",
        Phase::Preparation => "arena.preparation",
        Phase::Unknown => "arena.unknown",
    });
    let phase = if d.round == 0 {
        phase.to_owned()
    } else {
        l.tf("arena.round", &[("round", &d.round.to_string()), ("phase", phase)])
    };
    let opponent = t.next_team.as_ref().and_then(|key| {
        let weight = t.weights.get(key)?;
        let champions = req
            .players
            .iter()
            .filter(|p| p.team.as_ref() == Some(key))
            .map(|p| {
                let name = cx.catalog.champion_names.get(&p.champion).cloned().unwrap_or_else(|| p.champion.clone());
                cx.tile(&p.champion, name, cx.catalog.champion_icons.get(&p.champion).cloned(), String::new())
            })
            .collect();
        let seen = req
            .players
            .iter()
            .filter(|p| p.team.as_ref() == Some(key))
            .filter_map(|p| {
                let held = data.knowledge.held.get(&p.champion).filter(|held| !held.is_empty())?;
                let name = cx.catalog.champion_names.get(&p.champion).cloned().unwrap_or_else(|| p.champion.clone());
                let icon = cx.catalog.champion_icons.get(&p.champion).cloned();
                Some(Seen {
                    champion: cx.tile(&p.champion, name, icon, String::new()),
                    augments: held.iter().enumerate().map(|(slot, held)| cx.held(slot, held)).collect(),
                })
            })
            .collect();
        Some(Opponent { label: l.tf("arena.next_label", &[("weight", &cx.pct(*weight))]), champions, seen })
    });
    // Round cumulative shares so the three displayed percentages always add up to 100.
    let physical = (100.0 * t.physical).round();
    let mitigated = (100.0 * (t.physical + t.magic)).round();
    let mix = l.tf(
        "arena.mix",
        &[
            ("physical", &physical.to_string()),
            ("magic", &(mitigated - physical).to_string()),
            ("true", &(100.0 - mitigated).to_string()),
        ],
    );
    let penetration = Some(l.tf(
        "arena.pen",
        &[
            ("armor", &cx.pct(t.armor_pen_pct)),
            ("lethality", &l.number(t.lethality, 0, Sign::Negative)),
            ("mr", &cx.pct(t.magic_pen_pct)),
            ("flat", &l.number(t.magic_pen_flat, 0, Sign::Negative)),
        ],
    ));
    let run = d.run.active.then(|| {
        let key = if d.run.shardholder > 0.0 {
            "arena.held"
        } else if d.run.eligible {
            "arena.eligible"
        } else {
            "arena.run"
        };
        l.tf(
            key,
            &[
                ("anvils", &d.run.purchased_anvils.to_string()),
                ("cost", &d.run.anvil_cost.to_string()),
                ("bonus", &cx.pct(d.run.shardholder)),
            ],
        )
    });
    let notice = if d.kind == Some(Kind::Unreadable) {
        Some(l.t("arena.unreadable").to_owned())
    } else if d.reroll {
        Some(match (d.reroll_bar, d.ranked.first()) {
            (Some(bar), Some(best)) => {
                l.tf("arena.reroll_gap", &[("gap", &l.number(bar - best.score, 1, Sign::Negative))])
            }
            _ => l.t("arena.reroll").to_owned(),
        })
    } else if d.kind.is_some() && d.ranked.is_empty() {
        Some(l.t("arena.no_choice").to_owned())
    } else if d.kind.is_some() && !offer {
        // The cards are on screen but their positions are not: rank them here instead.
        let names: Vec<_> = d.ranked.iter().map(|c| cx.name(d.kind, c)).collect();
        Some(l.tf("arena.ranking", &[("names", &names.join(" › "))]))
    } else {
        let gain = d.reroll_others.filter(|gain| offer && *gain >= REROLL_POINTS && d.unreadable.is_empty());
        gain.map(|gain| l.tf("arena.reroll_others", &[("gain", &l.number(gain, 1, Sign::Negative))]))
    };
    let owned: Vec<&String> =
        me.map(|p| p.items.iter().filter_map(|rid| cx.catalog.items.get(rid)).collect()).unwrap_or_default();
    let buy = d.shop.first().or(d.next_buy.as_ref());
    let hero = buy.map(|c| {
        let missing = f64::from(c.cost) - req.gold.floor();
        let label = if missing > 0.0 {
            l.tf("arena.save_for", &[("gold", &l.number(missing, 0, Sign::Negative))])
        } else {
            l.tf("arena.buy_now", &[("cost", &c.cost.to_string())])
        };
        Hero {
            label,
            tile: cx.choice_tile(None, c, t).step(Step::Next),
            stat: Some(cx.estimate(c)),
            games: Some(cx.observed(c).unwrap_or_else(|| cx.reason(c, t))),
            tie: None,
        }
    });
    let route = d.route.as_ref().map(|r| {
        let next = buy.map(|c| c.id.as_str());
        let steps: Vec<Tile> = r
            .items
            .iter()
            .map(|id| {
                let step = if owned.contains(&id) {
                    Step::Owned
                } else if Some(id.as_str()) == next {
                    Step::Next
                } else {
                    Step::Future
                };
                cx.item(id).step(step)
            })
            .collect();
        let done = steps.iter().filter(|s| s.step == Some(Step::Owned)).count();
        let rate = r.top4.map_or_else(|| "—".to_owned(), |v| cx.pct(v));
        let mut detail =
            l.tf("arena.route_detail", &[("rate", &rate), ("games", &l.number(f64::from(r.games), 0, Sign::Negative))]);
        if let Some(place) = r.avg_place {
            detail = format!("{detail} · {}", l.tf("arena.place", &[("place", &l.number(place, 2, Sign::Negative))]));
        }
        Route {
            heading: (l.t("arena.route").to_owned(), Tone::Gold),
            count: format!("{done}/{}", steps.len()),
            steps,
            detail,
        }
    });
    let choices = d
        .shop
        .iter()
        .skip(1)
        .take(ALTERNATIVES)
        .map(|c| FooterChoice { tile: cx.choice_tile(None, c, t), stat: Some(cx.estimate(c)) })
        .collect();
    let boots = d.boots.as_ref().map_or(Boots::None, |c| Boots::Compact {
        label: l.t("arena.boots").to_owned(),
        tile: cx.choice_tile(None, c, t),
    });
    let swap = d.swap.as_ref().and_then(|c| {
        let sold = c.sell.as_ref()?;
        let (net, tone) = cx.estimate(c);
        Some(SwapRow {
            sell: cx.item(sold),
            buy: cx.choice_tile(None, c, t),
            headline: l
                .tf("arena.swap", &[("sell", &cx.catalog.item_name(sold, l.backend())), ("buy", &cx.name(None, c))]),
            detail: (
                l.tf(
                    "arena.swap_detail",
                    &[("refund", &c.refund.to_string()), ("loss", &c.loss.to_string()), ("net", &net)],
                ),
                tone,
            ),
            ready: req.gold + f64::from(c.refund) >= f64::from(c.cost),
        })
    });
    let mut held: Vec<Held> =
        req.augments.iter().map(|(id, level)| Held { ids: vec![id.clone()], level: *level }).collect();
    let unsure: Vec<Held> = me
        .and_then(|p| data.knowledge.held.get(&p.champion))
        .into_iter()
        .flatten()
        .filter(|h| h.only().is_none() && !h.ids.iter().any(|id| req.augments.contains_key(id)))
        .cloned()
        .collect();
    let augments_note = (!unsure.is_empty()).then(|| l.t("arena.augments_hover").to_owned());
    held.extend(unsure);
    let augments = held.iter().enumerate().map(|(slot, held)| cx.held(slot, held)).collect();
    ArenaBody {
        champion,
        phase,
        opponent,
        mix,
        penetration,
        partial: t.uncertain.then(|| l.t("arena.partial").to_owned()),
        run,
        notice,
        hero: if offer { None } else { hero },
        route,
        or_label: l.t("arena.alternatives").to_owned(),
        choices: if offer { Vec::new() } else { choices },
        boots: if offer { Boots::None } else { boots },
        swap: if offer { None } else { swap },
        augments_label: l.t("arena.augments_held").to_owned(),
        augments,
        augments_note,
    }
}
