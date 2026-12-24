//! What the engine hands out: the overlay view, the controls window, the capture rate and the
//! language of the titles to read, each sent only when it changed.

use riemann_vision::{Blocked, Card, MAYHEM, Profile, Rect, Size};
use serde::Serialize;

use super::{Effect, Engine, GIVE_UP_AFTER, NEWS_S, OFFLINE_AFTER_S, SLOW_AFTER_S};
use crate::{
    analysis::OfferStatus,
    api::{AugmentBindings, GameMode},
    game::{Match, MatchError},
    i18n::Locale,
    view::{Around, DesignRect, Lead, Silence, View, compose},
};

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Status {
    WaitingMatch,
    LiveUnavailable,
    Match(MatchError),
    Blocked(Blocked),
    BackendUnavailable,
    Offer(OfferStatus),
    Recommendations,
    NoLegendary(String),
    NoAugment(String),
    SharedAugment(String),
}

impl Status {
    fn text(&self, locale: Locale) -> String {
        let key = match self {
            Self::WaitingMatch => "status.waiting_match",
            Self::LiveUnavailable => "status.live_unavailable",
            Self::Match(error) => error.status_key(),
            Self::Blocked(Blocked::Incomplete) => "status.incomplete_panel",
            Self::Blocked(Blocked::ItemSelection) => "status.item_selection",
            Self::Blocked(Blocked::UnsupportedLayout) => "status.unsupported_layout",
            Self::BackendUnavailable => "status.backend_unavailable",
            Self::Offer(OfferStatus::Ready) => "status.offer_ready",
            Self::Offer(OfferStatus::SomeUnreadable) => "status.some_unreadable",
            Self::Offer(OfferStatus::CheckTitles) => "status.check_titles",
            Self::Recommendations => "status.recommendations",
            Self::NoLegendary(text) => return locale.tf("status.no_legendary", &[("text", text)]),
            Self::NoAugment(text) => return locale.tf("status.no_augment", &[("text", text)]),
            Self::SharedAugment(text) => return locale.tf("status.shared_augment", &[("text", text)]),
        };
        locale.t(key).to_owned()
    }
}

/// What the capture thread grabs for: a grab carries the match it was ordered in, so one that
/// started before a new match in the same window is not read as that match's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CaptureOrder {
    pub rate: CaptureRate,
    pub game: u64,
}

/// How often the capture thread grabs, and which card layouts it looks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureRate {
    Off,
    Idle(GameMode),
    /// A selection panel is up: cards change fast.
    Panel(GameMode),
}

impl CaptureRate {
    pub fn mode(self) -> Option<GameMode> {
        match self {
            Self::Off => None,
            Self::Idle(mode) | Self::Panel(mode) => Some(mode),
        }
    }

    pub fn profiles(self) -> &'static [Profile] {
        match self {
            Self::Off => &[],
            Self::Idle(GameMode::AramMayhem) | Self::Panel(GameMode::AramMayhem) => MAYHEM,
            Self::Idle(GameMode::Arena) | Self::Panel(GameMode::Arena) => riemann_vision::ARENA,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Controls {
    pub status: String,
    pub mode: Option<GameMode>,
    pub champion: Option<String>,
    pub cards: Vec<OfferedCard>,
    pub chosen: Vec<String>,
    pub weapon: Option<String>,
    pub overlay: bool,
    pub confirm_mayhem: bool,
    pub locale: &'static str,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OfferedCard {
    /// The card's identity on screen, as a string: JavaScript numbers cannot hold it.
    #[serde(serialize_with = "as_text")]
    pub card: u64,
    /// The resolved name; `None` needs a correction.
    pub name: Option<String>,
    /// What was read or typed on it when it resolved to nothing.
    pub read: Option<String>,
}

fn as_text<S: serde::Serializer>(card: &u64, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_str(card)
}

pub(super) struct Outputs {
    view_key: ViewKey,
    /// Composed only when its inputs changed.
    view: Option<View>,
    controls: Controls,
    capture: CaptureOrder,
    reading: Locale,
}

/// Everything the view is composed from. Most events change none of it, and comparing it
/// costs far less than composing the view.
#[derive(Debug, PartialEq)]
struct ViewKey {
    /// Counts every change to the analysis shown.
    shown: u64,
    client: Option<Size>,
    /// The offered cards, and whether each gets a badge: what is shown ranked it, and the
    /// scoreboard is not over it.
    cards: Vec<(Rect, bool)>,
    around: Around,
}

#[derive(Debug, Default)]
pub(super) struct Sent {
    view_key: Option<ViewKey>,
    view: Option<View>,
    controls: Option<Controls>,
    capture: Option<CaptureOrder>,
    reading: Option<Locale>,
}

impl Sent {
    pub(super) fn diff(&mut self, outputs: Outputs, out: &mut Vec<Effect>) {
        let Outputs { view_key, view, controls, capture, reading } = outputs;
        self.view_key = Some(view_key);
        // A new analysis with the same content draws nothing new.
        if let Some(view) = view.filter(|view| self.view.as_ref() != Some(view)) {
            out.push(Effect::Render(Box::new(view.clone())));
            self.view = Some(view);
        }
        if self.controls.as_ref() != Some(&controls) {
            out.push(Effect::Controls(controls.clone()));
            self.controls = Some(controls);
        }
        if self.capture != Some(capture) {
            out.push(Effect::Capture(capture));
            self.capture = Some(capture);
        }
        if self.reading != Some(reading) {
            out.push(Effect::Reading(reading));
            self.reading = Some(reading);
        }
    }
}

impl Engine {
    pub(super) fn outputs(&self, now: f64) -> Outputs {
        let session = &self.session;
        let shown = session.shown.as_ref();
        let badged = |(index, card): (usize, &Card)| {
            let ranked = shown.is_some_and(|shown| shown.ranks(index, card.fingerprint()));
            (card.bounds, ranked && !session.screen.board)
        };
        let view_key = ViewKey {
            shown: self.shown_changes,
            client: session.screen.client,
            cards: session.screen.offer.iter().flat_map(|o| o.cards.iter().enumerate().map(badged)).collect(),
            around: Around {
                minimized: session.minimized,
                outdated: shown.is_some_and(|shown| shown.outdated(now)),
                released: session.picks.released.as_ref().is_some_and(|build| {
                    shown.and_then(|shown| shown.analysis.items.as_ref()).is_some_and(|items| items.lacks(build))
                }),
                news: self.moved().is_some_and(|(_, at)| now - at < NEWS_S),
                given_up: session.failures >= GIVE_UP_AFTER,
                gold: session.game.as_ref().map_or(0, Match::whole_gold),
                silence: self.silence(now),
            },
        };
        let view = (self.sent.view_key.as_ref() != Some(&view_key)).then(|| self.view(&view_key));
        Outputs { view_key, view, controls: self.controls(), capture: self.capture_order(), reading: self.reading() }
    }

    /// The item the build left by itself, and when. What the player wants instead is no such change.
    fn moved(&self) -> Option<&(String, f64)> {
        let session = &self.session;
        session.course.as_ref().filter(|_| session.picks.wanted.is_none()).and_then(|course| course.moved.as_ref())
    }

    fn silence(&self, now: f64) -> Option<Silence> {
        let silent = self.silent_since.is_some_and(|at| now - at >= OFFLINE_AFTER_S);
        let slow = self.in_flight.iter().any(|(_, at)| now - at >= SLOW_AFTER_S);
        let minutes = |at: f64| ((now - at) / 60.0).max(0.0) as u64;
        (silent || slow).then(|| Silence { since: self.answered_at.map(minutes) })
    }

    fn view(&self, key: &ViewKey) -> View {
        let Some(client) = key.client else { return View::default() };
        let cards: Vec<(DesignRect, bool)> =
            key.cards.iter().map(|(card, badged)| (DesignRect::of(*card, client), *badged)).collect();
        let lead = Lead {
            wanted: self.session.picks.wanted.as_deref(),
            replaced: self.moved().map(|(item, _)| item.as_str()),
        };
        let analysis = self.session.shown.as_ref().map(|shown| shown.analysis.as_ref());
        compose(analysis, &cards, lead, key.around, self.locale)
    }

    pub(super) fn status(&self) -> &Status {
        self.outage.as_ref().map_or(&self.status, |outage| &outage.status)
    }

    fn controls(&self) -> Controls {
        let session = &self.session;
        let backend = self.locale.backend();
        let catalog = self.catalog.as_deref();
        let screen = &session.screen;
        Controls {
            status: self.status().text(self.locale),
            mode: session.game.as_ref().map(|g| g.mode),
            champion: session.game.as_ref().map(|g| g.alias.clone()),
            cards: screen
                .offer
                .iter()
                .flat_map(|o| &o.cards)
                .map(|card| {
                    let card = card.fingerprint();
                    OfferedCard {
                        card,
                        name: screen.titles.get(&card).map(|(_, name)| name.clone()),
                        read: screen.read.get(&card).cloned(),
                    }
                })
                .collect(),
            chosen: session
                .picks
                .chosen
                .iter()
                .map(|id| {
                    let name = catalog.map_or_else(|| id.clone(), |c| c.augment_name(id, backend));
                    let level = session.game.as_ref().and_then(|g| g.arena.as_ref()).and_then(|r| r.augments.get(id));
                    level.map_or(name.clone(), |l| format!("{name} +{l}"))
                })
                .collect(),
            weapon: match &session.picks.binding {
                Some(AugmentBindings::Locked { weapon_of_destiny_item_id: id }) => {
                    Some(catalog.map_or_else(|| id.clone(), |c| c.item_name(id, backend)))
                }
                Some(AugmentBindings::Auto | AugmentBindings::SoldOrUnknown) | None => None,
            },
            overlay: self.overlay,
            confirm_mayhem: self.confirm_mayhem,
            locale: self.locale.code(),
        }
    }

    fn capture_order(&self) -> CaptureOrder {
        CaptureOrder { rate: self.capture_rate(), game: self.matches }
    }

    fn capture_rate(&self) -> CaptureRate {
        let screen = &self.session.screen;
        let Some(game) = self.session.game.as_ref().filter(|_| self.focused()) else { return CaptureRate::Off };
        if screen.offer.is_some() || matches!(screen.blocked, Some(Blocked::Incomplete | Blocked::ItemSelection)) {
            CaptureRate::Panel(game.mode)
        } else {
            CaptureRate::Idle(game.mode)
        }
    }
}
