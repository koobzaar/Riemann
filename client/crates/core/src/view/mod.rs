//! What the overlay draws, decided in Rust and sent whole to the web UI, which only lays it
//! out. Positions are in design pixels: the client area scaled to 1920 wide.

mod arena;
mod badge;
mod footer;
mod panel;
#[cfg(test)]
mod tests;
mod tile;

pub use arena::{ArenaBody, Opponent as ArenaOpponent, Route as ArenaRoute, Seen as ArenaSeen};
pub use badge::BadgeView;
pub use footer::{Boots, BootsLine, Choice, DefenseChipView, DefenseRow, Footer};
pub use panel::{Body, BuildCard, Hero, Labeled, SwapRow, Track};
use riemann_vision::{Rect, Size};
use serde::{Deserialize, Serialize};
pub use tile::{Step, Tile};

use crate::analysis::Analysis;

pub const DESIGN_WIDTH: f64 = 1920.0;

/// A point on the design stage, the 1920-wide canvas the pages lay out.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DesignPoint {
    pub x: f64,
    pub y: f64,
}

impl DesignPoint {
    /// The client pixel `(dx, dy)` of a client of `client` size.
    pub fn of(dx: i32, dy: i32, client: Size) -> Self {
        let scale = DESIGN_WIDTH / f64::from(client.width.max(1));
        Self { x: f64::from(dx) * scale, y: f64::from(dy) * scale }
    }

    /// A finite point on the stage, or `None` for one the stage cannot hold.
    pub fn on_stage(self) -> Option<Self> {
        let clamp = |v: f64| v.is_finite().then(|| v.clamp(0.0, DESIGN_WIDTH));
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
        let scale = DESIGN_WIDTH / f64::from(client.width.max(1));
        let at = |v: i32| f64::from(v) * scale;
        Self { left: at(rect.left), top: at(rect.top), right: at(rect.right), bottom: at(rect.bottom) }
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct PanelView {
    pub bar: String,
    pub minimized: bool,
    pub preview: Option<Tile>,
    /// The button that lets go of the player's build, or takes back the one let go last.
    pub switch_build: Option<String>,
    /// Said on the bar while the backend does not answer: what is shown may be out of date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offline: Option<String>,
    /// Absent while minimized.
    pub body: Option<Body>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct View {
    /// The cards on offer, with a badge or without: the page keeps clear of them, and the app
    /// watches presses on them to learn the pick.
    pub cards: Vec<DesignRect>,
    pub badges: Vec<BadgeView>,
    pub panel: Option<PanelView>,
}

impl View {
    pub fn is_empty(&self) -> bool {
        self.badges.is_empty() && self.panel.is_none()
    }
}

/// What the view shows besides its analysis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Around {
    pub minimized: bool,
    /// A card the analysis ranked is gone, so the others keep their scores and lose their places.
    pub outdated: bool,
    /// The player let go of a build and can take it back.
    pub released: bool,
}

/// The badges and the Build panel. `cards`: the offered cards, left to right, `None` for one that
/// gets no badge. Written in the analysis' language, so a view never mixes two.
pub fn compose(
    analysis: &Analysis,
    cards: &[Option<DesignRect>],
    around: Around,
) -> (Vec<BadgeView>, Option<PanelView>) {
    let Around { minimized, outdated, released } = around;
    let locale = analysis.locale;
    if let Some(result) = &analysis.arena {
        return arena::compose(result, &analysis.catalog, locale, cards, minimized, outdated);
    }
    let badges = analysis
        .offered
        .as_ref()
        .map(|offered| badge::badges(offered, cards, offered.partial || outdated, locale))
        .unwrap_or_default();
    let panel = analysis.items.as_ref().map(|items| PanelView {
        bar: locale.t("ui.build_bar").to_owned(),
        minimized,
        preview: if minimized { panel::preview(items) } else { None },
        switch_build: panel::switch(items, released).filter(|_| !minimized).map(|key| locale.t(key).to_owned()),
        offline: None,
        body: (!minimized).then(|| panel::body(items, locale)),
    });
    (badges, panel)
}
