//! What the overlay draws, decided in Rust and sent whole to the web UI, which only lays it
//! out. Positions are in design pixels, on a stage of at least 1920 × 1080 over the client area.

mod against;
mod arena;
mod build;
mod effect;
mod gold;
mod offer;
mod panel;
mod piece;
mod price;
#[cfg(test)]
mod tests;
mod why;

pub use against::{Against, Alert, Face, Foe, Share, Worth};
pub use effect::{Change, Effect, TrioView};
pub use gold::GoldLine;
pub use offer::{BadgeView, Notice, OfferView, Table, TableRow};
pub use panel::{
    Action, Anvils, Axis, Body, BuildCard, First, Held, Hero, Main, Mark, Note, PanelView, Picker, Rival, Rivals,
    SaleView, Step, Steps, Strip, Tile, Tiles, Track,
};
pub use piece::{Coin, CoinState, Piece, Place, Shape, Slot, Spread};
pub(crate) use piece::{augment, champion};
use riemann_vision::{Rect, Size};
use serde::{Deserialize, Serialize};
pub use why::{Fact, Versus, WhyCard, WhyRow};

use self::piece::Pen;
use crate::{analysis::Analysis, api::GameMode, i18n::Locale};

/// Design pixels in a client pixel. The stage is the client area, whatever its shape, scaled to
/// hold 1920 × 1080: an ultrawide one gets a wider stage, never a lower one. `stageOf` in
/// app/ui/src/overlay/layout.ts is the same rule.
fn design_scale(client: Size) -> f64 {
    (1920.0 / f64::from(client.width.max(1))).max(1080.0 / f64::from(client.height.max(1)))
}

/// A point on the design stage.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DesignPoint {
    pub x: f64,
    pub y: f64,
}

impl DesignPoint {
    /// The client pixel `(dx, dy)` of a client of `client` size.
    pub fn of(dx: i32, dy: i32, client: Size) -> Self {
        let scale = design_scale(client);
        Self { x: f64::from(dx) * scale, y: f64::from(dy) * scale }
    }

    /// `None` for a point no stage holds. How far a stage goes depends on the client, so the page
    /// brings back a point past its end.
    pub fn on_stage(self) -> Option<Self> {
        let clamp = |v: f64| v.is_finite().then(|| v.max(0.0));
        Some(Self { x: clamp(self.x)?, y: clamp(self.y)? })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DesignRect {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
}

impl DesignRect {
    pub fn contains(self, point: DesignPoint) -> bool {
        (self.left..self.right).contains(&point.x) && (self.top..self.bottom).contains(&point.y)
    }

    /// A client-pixel rectangle on a client of `client` size.
    pub fn of(rect: Rect, client: Size) -> Self {
        let scale = design_scale(client);
        let at = |v: i32| f64::from(v) * scale;
        Self { left: at(rect.left), top: at(rect.top), right: at(rect.right), bottom: at(rect.bottom) }
    }
}

/// The backend does not answer: what is shown may be out of date.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Offline {
    pub title: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct View {
    /// The game's own screen under the overlay, which the page keeps clear of.
    pub mode: Option<GameMode>,
    /// The cards on offer, with a badge or without: the page keeps clear of them, and the app
    /// watches presses on them to learn the pick.
    pub cards: Vec<DesignRect>,
    pub badges: Vec<BadgeView>,
    /// Beside the cards, while they are on screen.
    pub offer: Option<OfferView>,
    /// The Build panel, while no card is.
    pub panel: Option<PanelView>,
    pub offline: Option<Offline>,
}

impl View {
    pub fn is_empty(&self) -> bool {
        self.badges.is_empty() && self.offer.is_none() && self.panel.is_none() && self.offline.is_none()
    }
}

/// The backend does not answer, or takes too long.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Silence {
    /// Whole minutes since it last answered; `None` when it never did.
    pub since: Option<u64>,
}

/// What the view shows besides its analysis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Around {
    pub minimized: bool,
    /// A card the analysis ranked is gone, so the others keep their scores and lose their places.
    pub outdated: bool,
    /// The player let go of a build and can take it back.
    pub released: bool,
    /// The build changed by itself a moment ago: the strip tells it too.
    pub news: bool,
    /// The cards left unread will not be read by waiting.
    pub given_up: bool,
    /// The whole gold in hand.
    pub gold: u32,
    pub silence: Option<Silence>,
}

/// The next item as the player and the overlay settled it, against what the backend ranks first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Lead<'a> {
    /// The item the player wants next.
    pub wanted: Option<&'a str>,
    /// The item that led until the backend ranked another first.
    pub replaced: Option<&'a str>,
}

/// The overlay for `analysis`. `cards`: the offered cards, left to right, each with whether the
/// analysis is about it. `bag`: the numbers of the items held now, which the analysis may not have
/// seen yet, as `around` has the gold. Written in the analysis' language, so a view never mixes two.
pub fn compose(
    analysis: Option<&Analysis>,
    cards: &[(DesignRect, bool)],
    lead: Lead<'_>,
    around: Around,
    bag: &[u32],
    locale: Locale,
) -> View {
    let locale = analysis.map_or(locale, |analysis| analysis.locale);
    let mode = |analysis: &Analysis| if analysis.arena.is_some() { GameMode::Arena } else { GameMode::AramMayhem };
    let mut view = View {
        mode: analysis.map(mode),
        cards: cards.iter().map(|(card, _)| *card).collect(),
        offline: around.silence.map(|silence| offline(silence, locale)),
        ..View::default()
    };
    let Some(analysis) = analysis else { return view };
    let pen = Pen::new(&analysis.catalog, locale).calling(&analysis.champions).holding(bag);
    let badged: Vec<Option<DesignRect>> = cards.iter().map(|(card, ranked)| ranked.then_some(*card)).collect();
    if let Some(result) = &analysis.arena {
        arena::compose(result, &badged, around, pen, &mut view);
        return view;
    }
    let suggested = analysis.items.as_ref();
    let led = suggested.zip(lead.wanted).map(|(items, id)| items.leading_with(id, &analysis.catalog, locale));
    let items = led.as_ref().or(suggested);
    if cards.is_empty() {
        view.panel = items.zip(suggested).map(|(items, suggested)| build::panel(items, suggested, lead, around, pen));
    } else if let Some(offered) = &analysis.offered {
        let (badges, offer) =
            offer::offer(offered, items, lead.wanted.is_some(), &analysis.chosen, &badged, around, pen);
        view.badges = badges;
        view.offer = offer;
    }
    view
}

fn offline(silence: Silence, locale: Locale) -> Offline {
    let text = match silence.since {
        None => locale.t("offline.never").to_owned(),
        Some(0) => locale.t("offline.now").to_owned(),
        Some(1) => locale.t("offline.minute").to_owned(),
        Some(minutes) => locale.tf("offline.minutes", &[("minutes", &minutes.to_string())]),
    };
    Offline { title: locale.t("offline.title").to_owned(), text }
}
