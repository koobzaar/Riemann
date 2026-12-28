//! What the engine hands out: the overlay view, the controls window, the capture rate and the
//! language of the titles to read, each sent only when it changed.

use riemann_vision::{Blocked, Card, MAYHEM, Profile, Rect, Size};
use serde::Serialize;

use super::{Effect, Engine, GIVE_UP_AFTER, MAX_CHOSEN, NEWS_S, OFFLINE_AFTER_S, SLOW_AFTER_S};
use crate::{
    analysis::{Doubt, OfferStatus},
    api::{GameMode, Unnamed},
    arena::MAX_AUGMENTS,
    game::{Match, MatchError},
    i18n::Locale,
    view::{self, Around, DesignRect, Lead, Piece, Silence, View, compose},
};

/// What the engine is at. The log has every change of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    WaitingMatch,
    LiveUnavailable,
    Match(MatchError),
    Blocked(Blocked),
    BackendUnavailable,
    Offer(OfferStatus),
    Recommendations,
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

/// What the controls window shows.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Controls {
    pub overlay: bool,
    /// The champion played; `None` outside a match.
    pub champion: Option<Piece>,
    pub mode: Option<GameMode>,
    /// `None` while a match goes well: the overlay says the rest.
    pub message: Option<Message>,
    /// The cards on offer the player has to name.
    pub cards: Vec<AskedCard>,
    pub chosen: Vec<Chosen>,
    /// The player can hold one more augment.
    pub room: bool,
    /// Why what the player typed adds no augment.
    pub refused: Option<String>,
    /// The game patch the recommendations come from.
    pub patch: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Message {
    pub text: String,
    /// Something keeps Riemann from working.
    pub wrong: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Chosen {
    pub piece: Piece,
    /// 1 to 3 in Arena.
    pub level: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AskedCard {
    /// The card's identity on screen, as a string: JavaScript numbers cannot hold it.
    #[serde(serialize_with = "as_text")]
    pub card: u64,
    /// Its place on screen, from 1 on the left.
    pub position: u8,
    /// What was read or typed on it.
    pub text: String,
    pub why: Asked,
}

/// Why the player has to name a card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Asked {
    Unread,
    /// The player's text for it was looked up, and names nothing.
    Unknown,
    /// Another card reads the same.
    Twice,
    /// It reads as an augment the player holds.
    Held,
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
    /// The items held. They change in the same reading as the gold they cost.
    bag: Vec<u32>,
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
            out.push(Effect::Controls(Box::new(controls.clone())));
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
            bag: session.game.as_ref().map_or_else(Vec::new, |game| game.items.clone()),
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
        compose(analysis, &cards, lead, key.around, &key.bag, self.locale)
    }

    pub fn status(&self) -> Status {
        self.outage.as_ref().map_or(self.status, |outage| outage.status)
    }

    fn message(&self) -> Option<Message> {
        let (key, wrong) = if self.session.game.is_some() {
            match self.status() {
                Status::LiveUnavailable => ("status.live_unavailable", true),
                Status::BackendUnavailable => ("status.backend_unavailable", true),
                Status::Blocked(Blocked::UnsupportedLayout) => ("status.unsupported_layout", true),
                Status::Match(MatchError::CatalogMissing) => ("status.catalog_missing", true),
                Status::Match(MatchError::Invalid) => ("status.invalid_match", true),
                Status::WaitingMatch
                | Status::Match(MatchError::Ended | MatchError::UnsupportedMode)
                | Status::Blocked(Blocked::Incomplete | Blocked::ItemSelection)
                | Status::Offer(_)
                | Status::Recommendations => return None,
            }
        } else if self.status() == Status::Match(MatchError::UnsupportedMode) {
            ("status.unsupported_mode", false)
        } else if self.reached == Some(false) {
            ("status.backend_unavailable", true)
        } else if self.window.is_some() && self.port_taken {
            ("status.port_taken", true)
        } else if self.window.is_some() && self.status() != Status::Match(MatchError::Ended) {
            ("status.loading_match", false)
        } else {
            ("status.waiting_match", false)
        };
        Some(Message { text: self.locale.t(key).to_owned(), wrong })
    }

    fn controls(&self) -> Controls {
        let session = &self.session;
        let catalog = self.catalog.as_deref();
        let arena = session.game.as_ref().and_then(|game| game.arena.as_deref());
        let most = if arena.is_some() { MAX_AUGMENTS } else { MAX_CHOSEN };
        let level = |id: &String| arena.and_then(|arena| arena.augments.get(id)).copied().unwrap_or(1);
        Controls {
            overlay: self.overlay,
            champion: session.game.as_ref().map(|game| view::champion(game, catalog)),
            mode: session.game.as_ref().map(|game| game.mode),
            message: self.message(),
            cards: self.asked(),
            chosen: (session.picks.chosen.iter())
                .map(|id| Chosen { piece: view::augment(id, catalog, self.locale), level: level(id) })
                .collect(),
            room: session.game.is_some() && catalog.is_some() && session.picks.chosen.len() < most,
            refused: session.refused.as_ref().map(|(text, why)| {
                let key = match why {
                    Unnamed::Unknown => "status.no_augment",
                    Unnamed::Shared(_) => "status.shared_augment",
                };
                self.locale.tf(key, &[("text", text)])
            }),
            patch: catalog.and_then(|catalog| catalog.patch.clone()).or_else(|| self.patch.clone()),
        }
    }

    /// The cards on screen that will not come out right by themselves.
    fn asked(&self) -> Vec<AskedCard> {
        let screen = &self.session.screen;
        let cards = (1..).zip(screen.fingerprints().into_iter().enumerate());
        cards
            .filter_map(|(position, (index, card))| {
                let why = self.doubt(index, card).or_else(|| self.nameless(card))?;
                let name = screen.titles.get(&card).map(|(_, name)| name);
                let text = screen.corrections.get(&card).or(name).or(screen.read.get(&card));
                Some(AskedCard { card, position, text: text.cloned().unwrap_or_default(), why })
            })
            .collect()
    }

    /// What is wrong with the title read on a card, by the analysis shown.
    fn doubt(&self, index: usize, card: u64) -> Option<Asked> {
        let shown = self.session.shown.as_ref().filter(|shown| shown.ranks(index, card))?;
        let doubts = &shown.analysis.offered.as_ref()?.doubts;
        doubts.iter().find(|(doubted, _)| *doubted == index).map(|(_, doubt)| match doubt {
            Doubt::Twice => Asked::Twice,
            Doubt::Held => Asked::Held,
        })
    }

    /// The text typed for the card names nothing, or was refused, or it was read in vain long
    /// enough.
    fn nameless(&self, card: u64) -> Option<Asked> {
        let screen = &self.session.screen;
        if screen.titles.contains_key(&card) || screen.readings.contains_key(&card) || screen.shards.contains_key(&card)
        {
            return None;
        }
        if let Some(typed) = screen.corrections.get(&card) {
            return Some(if screen.read.get(&card) == Some(typed) { Asked::Unknown } else { Asked::Unread });
        }
        let given_up = self.session.failures >= GIVE_UP_AFTER && screen.unreadable.contains(&card);
        (given_up || screen.refused.contains_key(&card)).then_some(Asked::Unread)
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
