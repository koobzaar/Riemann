//! The capture sampler: a cheap probe of the cards' top
//! band until it passes, then the card area, read while the panel stays up.

use riemann_core::{
    arena,
    engine::Capture,
    source::{FrameSource, Pixels},
};
use riemann_vision::{
    ARENA, Blocked, Frame, Panel, Profile, Rect, Size, band_region, board, card_region, hud, inspect, probe, scaled,
};
use std::sync::Arc;

/// After a two-of-three probe found no panel (bright scenery behind the band), only a strict
/// probe reads the card area for this long: one 1080p card grab per minute stays far inside
/// the idle pixel budget.
const TOLERANT_BACKOFF_S: f64 = 60.0;

/// An open scoreboard is read this often.
const BOARD_EVERY_S: f64 = 0.25;

/// The screen goes black for less than this between scenes.
const BLACK_S: f64 = 5.0;

/// The game window, as the sampler checks it around each grab.
pub trait GameScreen {
    /// The client area in screen pixels; `None` once the window is gone.
    fn client(&self) -> Option<Rect>;
    /// Whether `area` (screen pixels) shows the game, uncovered and in the foreground.
    fn unobscured(&self, area: Rect) -> bool;
    /// The cursor, in screen pixels.
    fn cursor(&self) -> Option<(i32, i32)> {
        None
    }
}

#[derive(Debug)]
pub struct Sampler {
    /// A panel was seen: grab the card area directly and probe its band tolerantly.
    panel_mode: bool,
    tolerant_after: f64,
    black_since: Option<f64>,
    band: Pixels,
    cards: Pixels,
    top: Pixels,
    side: Pixels,
    hud_after: f64,
    strip: Pixels,
    board: Pixels,
    board_after: f64,
}

impl Default for Sampler {
    fn default() -> Self {
        Self {
            panel_mode: false,
            tolerant_after: f64::NEG_INFINITY,
            black_since: None,
            band: Pixels::default(),
            cards: Pixels::default(),
            top: Pixels::default(),
            side: Pixels::default(),
            hud_after: f64::NEG_INFINITY,
            strip: Pixels::default(),
            board: Pixels::default(),
            board_after: f64::NEG_INFINITY,
        }
    }
}

impl Sampler {
    /// Forgets the panel last seen: the game lost the focus, or another mode started.
    pub fn reset(&mut self) {
        self.panel_mode = false;
        self.tolerant_after = f64::NEG_INFINITY;
        self.black_since = None;
        self.hud_after = f64::NEG_INFINITY;
        self.board_after = f64::NEG_INFINITY;
    }

    pub fn sample(
        &mut self,
        screen: &impl GameScreen,
        frames: &mut dyn FrameSource,
        profiles: &[Profile],
        now: f64,
    ) -> Capture {
        let Some(bounds) = screen.client() else { return Capture::Unusable };
        let (Ok(width), Ok(height)) = (u32::try_from(bounds.width()), u32::try_from(bounds.height())) else {
            return Capture::Unusable;
        };
        // A minimized window reports an empty client.
        if width == 0 || height == 0 {
            return Capture::Unusable;
        }
        let client = Size::new(width, height);
        if profiles == ARENA
            && client.has_measured_hud()
            && let Some(open) = self.scoreboard(screen, frames, now, bounds, client)
        {
            return open;
        }
        let seen = self.panel(screen, frames, profiles, now, bounds, client);
        if profiles != ARENA || !client.has_measured_hud() || now < self.hud_after {
            return seen;
        }
        let Capture::Seen { panel, .. } = seen else {
            return seen;
        };
        // The round and the standings move much more slowly than rerolls.
        // An obscured scoreboard need not hide three readable cards.
        self.hud_after = now + 1.0;
        let Ok(top) = grab(screen, frames, bounds, scaled(hud::TOP, client), &mut self.top, client) else {
            return Capture::Seen { client, panel };
        };
        let Ok(side) = grab(screen, frames, bounds, scaled(hud::SIDE, client), &mut self.side, client) else {
            return Capture::Seen { client, panel };
        };
        Capture::Arena { client, panel, hud: Arc::new(arena::hud::observe(&top, &side)) }
    }

    /// The scoreboard, while it is open: it hides the cards, so they are not looked for.
    fn scoreboard(
        &mut self,
        screen: &impl GameScreen,
        frames: &mut dyn FrameSource,
        now: f64,
        bounds: Rect,
        client: Size,
    ) -> Option<Capture> {
        let strip = grab(screen, frames, bounds, scaled(board::PROBE, client), &mut self.strip, client).ok()?;
        if !board::probe(&strip) {
            self.board_after = f64::NEG_INFINITY;
            return None;
        }
        if now < self.board_after {
            return Some(Capture::Board { client, board: None });
        }
        self.board_after = now + BOARD_EVERY_S;
        let cursor = screen.cursor().map(|(x, y)| (x - bounds.left, y - bounds.top));
        let frame = grab(screen, frames, bounds, scaled(board::REGION, client), &mut self.board, client).ok()?;
        Some(Capture::Board { client, board: arena::board::observe(&frame, cursor).map(Arc::new) })
    }

    fn panel(
        &mut self,
        screen: &impl GameScreen,
        frames: &mut dyn FrameSource,
        profiles: &[Profile],
        now: f64,
        bounds: Rect,
        client: Size,
    ) -> Capture {
        let seen = |panel| Capture::Seen { client, panel };
        let regions = band_region(profiles, client).zip(card_region(profiles, client));
        let Some((band, cards)) = regions.filter(|_| client.is_supported()) else {
            // A window caught mid-switch (to fullscreen, behind another) says nothing of its layout.
            return if screen.unobscured(bounds) {
                seen(Panel::Blocked(Blocked::UnsupportedLayout))
            } else {
                Capture::Unusable
            };
        };
        if self.panel_mode {
            // The band lies inside the card area: one grab serves the probe and inspection.
            let frame = match grab(screen, frames, bounds, cards, &mut self.cards, client) {
                Ok(frame) => frame,
                Err(failed) => return failed,
            };
            if !probe(&frame, profiles, true) {
                self.panel_mode = false;
                return seen(Panel::None);
            }
            let panel = inspect(&frame, profiles);
            self.panel_mode = panel != Panel::None;
            return seen(panel);
        }
        let strip = match grab(screen, frames, bounds, band, &mut self.band, client) {
            Ok(frame) => frame,
            Err(failed) => return failed,
        };
        if strip.is_black() {
            let since = *self.black_since.get_or_insert(now);
            let hidden = now - since >= BLACK_S;
            return seen(if hidden { Panel::Blocked(Blocked::UnsupportedLayout) } else { Panel::None });
        }
        self.black_since = None;
        let strict = probe(&strip, profiles, false);
        if !strict && !(now >= self.tolerant_after && probe(&strip, profiles, true)) {
            return seen(Panel::None);
        }
        let panel = match grab(screen, frames, bounds, cards, &mut self.cards, client) {
            Ok(frame) => inspect(&frame, profiles),
            Err(failed) => return failed,
        };
        self.panel_mode = panel != Panel::None;
        if !strict && !self.panel_mode {
            self.tolerant_after = now + TOLERANT_BACKOFF_S;
        }
        seen(panel)
    }
}

/// Grabs `region` (client pixels) into `into`. The window is checked after the grab: pixels
/// taken while it moved or was covered are not the game's.
fn grab<'a>(
    screen: &impl GameScreen,
    frames: &mut dyn FrameSource,
    bounds: Rect,
    region: Rect,
    into: &'a mut Pixels,
    client: Size,
) -> Result<Frame<'a>, Capture> {
    let area = region.offset(bounds.left, bounds.top);
    let grabbed = frames.grab(area, into);
    if screen.client() != Some(bounds) || !screen.unobscured(area) {
        return Err(Capture::Unusable);
    }
    grabbed.map_err(|_| Capture::Missed)?;
    let size = |v: i32| usize::try_from(v).ok();
    if (Some(into.width), Some(into.height)) != (size(region.width()), size(region.height())) {
        return Err(Capture::Missed);
    }
    Frame::new(&into.data, into.width, into.height, into.layout, client, (region.left, region.top))
        .map_err(|_| Capture::Missed)
}

#[cfg(test)]
mod tests {
    use riemann_core::source::SourceError;
    use riemann_testdata::{Image, recorded_frame};
    use riemann_vision::{Layout, MAYHEM};

    use super::*;

    /// A game at the screen's origin, 1440p unless said otherwise.
    struct Window {
        client: Rect,
        covered: bool,
    }

    impl Window {
        const QHD: Rect = Rect::new(0, 0, 2560, 1440);

        fn shown() -> Self {
            Self { client: Self::QHD, covered: false }
        }
    }

    impl GameScreen for Window {
        fn client(&self) -> Option<Rect> {
            Some(self.client)
        }

        fn unobscured(&self, _: Rect) -> bool {
            !self.covered
        }
    }

    /// Screen pixels: a recorded card area at its place in the client, nothing elsewhere.
    struct Tape {
        image: Image,
        grabs: Vec<Rect>,
    }

    const ORIGIN: (i32, i32) = (328, 256);

    impl FrameSource for Tape {
        fn grab(&mut self, area: Rect, into: &mut Pixels) -> Result<(), SourceError> {
            self.grabs.push(area);
            let outside = || SourceError::Unavailable("outside the recording".into());
            let x = usize::try_from(area.left - ORIGIN.0).map_err(|_| outside())?;
            let y = usize::try_from(area.top - ORIGIN.1).map_err(|_| outside())?;
            let (width, height) = (area.width() as usize, area.height() as usize);
            if x + width > self.image.width || y + height > self.image.height {
                return Err(outside());
            }
            let mut data = Vec::with_capacity(width * height * 3);
            for row in y..y + height {
                let start = (row * self.image.width + x) * 3;
                data.extend_from_slice(&self.image.rgb[start..start + width * 3]);
            }
            *into = Pixels { width, height, layout: Layout::Rgb, data };
            Ok(())
        }
    }

    fn tape(name: &str) -> Tape {
        Tape { image: recorded_frame(&format!("mayhem_{name}.png")), grabs: Vec::new() }
    }

    #[test]
    fn a_panel_is_probed_then_read_then_followed_with_one_grab() {
        let (mut sampler, window, mut tape) = (Sampler::default(), Window::shown(), tape("13-45"));
        let capture = sampler.sample(&window, &mut tape, MAYHEM, 0.0);
        let Capture::Seen { panel: Panel::Offer(offer), .. } = capture else { panic!("no offer: {capture:?}") };
        assert_eq!(offer.cards.len(), 3);
        assert_eq!(tape.grabs.len(), 2, "band, then cards");
        assert!(tape.grabs[0].height() < tape.grabs[1].height(), "the probe grabs only the thin band");

        tape.grabs.clear();
        let capture = sampler.sample(&window, &mut tape, MAYHEM, 0.1);
        assert!(matches!(capture, Capture::Seen { panel: Panel::Offer(_), .. }));
        assert_eq!(tape.grabs.len(), 1, "panel mode: the card area alone");
    }

    #[test]
    fn a_covered_or_minimized_game_is_unusable_not_a_layout() {
        let (mut sampler, mut tape) = (Sampler::default(), tape("13-45"));
        let covered = Window { client: Window::QHD, covered: true };
        assert_eq!(sampler.sample(&covered, &mut tape, MAYHEM, 0.0), Capture::Unusable);
        let minimized = Window { client: Rect::new(0, 0, 0, 0), covered: false };
        assert_eq!(sampler.sample(&minimized, &mut tape, MAYHEM, 0.0), Capture::Unusable);
        let switching = Window { client: Rect::new(0, 0, 300, 200), covered: true };
        assert_eq!(sampler.sample(&switching, &mut tape, MAYHEM, 0.0), Capture::Unusable);
        let small = Window { client: Rect::new(0, 0, 300, 200), covered: false };
        assert!(matches!(
            sampler.sample(&small, &mut tape, MAYHEM, 0.0),
            Capture::Seen { panel: Panel::Blocked(Blocked::UnsupportedLayout), .. }
        ));
    }

    #[test]
    fn a_screen_that_stays_black_is_a_game_that_cannot_be_seen() {
        let (mut sampler, window, mut black) = (Sampler::default(), Window::shown(), tape("13-45"));
        black.image.rgb.fill(0);
        let unseen =
            |capture| matches!(capture, Capture::Seen { panel: Panel::Blocked(Blocked::UnsupportedLayout), .. });
        assert!(!unseen(sampler.sample(&window, &mut black, MAYHEM, 0.0)), "it may be between two scenes");
        assert!(unseen(sampler.sample(&window, &mut black, MAYHEM, BLACK_S)));
    }

    /// Answers every grab with a frame of another size than asked.
    struct Shrunk;

    impl FrameSource for Shrunk {
        fn grab(&mut self, area: Rect, into: &mut Pixels) -> Result<(), SourceError> {
            let (width, height) = (area.width() as usize - 1, area.height() as usize);
            *into = Pixels { width, height, layout: Layout::Rgb, data: vec![0; width * height * 3] };
            Ok(())
        }
    }

    #[test]
    fn pixels_of_another_size_than_the_region_are_a_miss() {
        assert_eq!(Sampler::default().sample(&Window::shown(), &mut Shrunk, MAYHEM, 0.0), Capture::Missed);
    }

    /// A game whose window moves right after its first look.
    struct Moving {
        looks: std::cell::Cell<u32>,
    }

    impl GameScreen for Moving {
        fn client(&self) -> Option<Rect> {
            let look = self.looks.get();
            self.looks.set(look + 1);
            Some(if look == 0 { Window::QHD } else { Window::QHD.offset(40, 0) })
        }

        fn unobscured(&self, _: Rect) -> bool {
            true
        }
    }

    #[test]
    fn a_window_that_moved_during_the_grab_is_not_read() {
        let moving = Moving { looks: std::cell::Cell::new(0) };
        assert_eq!(Sampler::default().sample(&moving, &mut tape("13-45"), MAYHEM, 0.0), Capture::Unusable);
    }

    /// Bright scenery behind the band at 1440p: lit everywhere left of reference x 380, so two
    /// of the three Mayhem strips pass and no card is there.
    #[derive(Default)]
    struct Scenery {
        grabs: usize,
    }

    impl FrameSource for Scenery {
        fn grab(&mut self, area: Rect, into: &mut Pixels) -> Result<(), SourceError> {
            self.grabs += 1;
            let mut data = Vec::new();
            for _ in area.top..area.bottom {
                for x in area.left..area.right {
                    let value = if x / 4 < 380 { 255 } else { 0 };
                    data.extend_from_slice(&[value; 3]);
                }
            }
            *into = Pixels { width: area.width() as usize, height: area.height() as usize, layout: Layout::Rgb, data };
            Ok(())
        }
    }

    #[test]
    fn bright_scenery_gets_a_close_look_once_a_minute() {
        let (mut sampler, window, mut scenery) = (Sampler::default(), Window::shown(), Scenery::default());
        let seen = sampler.sample(&window, &mut scenery, MAYHEM, 0.0);
        assert!(matches!(seen, Capture::Seen { panel: Panel::None, .. }), "{seen:?}");
        assert_eq!(scenery.grabs, 2, "two lit strips: the card area is read");
        scenery.grabs = 0;
        sampler.sample(&window, &mut scenery, MAYHEM, 1.0);
        assert_eq!(scenery.grabs, 1, "the band alone until the minute is over");
        scenery.grabs = 0;
        sampler.sample(&window, &mut scenery, MAYHEM, TOLERANT_BACKOFF_S);
        assert_eq!(scenery.grabs, 2);
    }

    /// The recorded scoreboard over nothing, or nothing once it is closed.
    struct Scoreboard {
        image: Image,
        open: bool,
        grabs: usize,
    }

    impl FrameSource for Scoreboard {
        fn grab(&mut self, area: Rect, into: &mut Pixels) -> Result<(), SourceError> {
            self.grabs += 1;
            let mut data = Vec::new();
            for y in area.top..area.bottom {
                for x in area.left..area.right {
                    let inside = self.open && (800..1760).contains(&x) && (412..1264).contains(&y);
                    let at = if inside { ((y - 412) as usize * self.image.width + (x - 800) as usize) * 3 } else { 0 };
                    data.extend_from_slice(if inside { &self.image.rgb[at..at + 3] } else { &[0; 3] });
                }
            }
            *into = Pixels { width: area.width() as usize, height: area.height() as usize, layout: Layout::Rgb, data };
            Ok(())
        }
    }

    #[test]
    fn an_open_scoreboard_is_read_now_and_then_and_hides_the_cards() {
        let (mut sampler, window) = (Sampler::default(), Window::shown());
        let mut screen = Scoreboard { image: recorded_frame("arena_board.png"), open: true, grabs: 0 };
        let capture = sampler.sample(&window, &mut screen, ARENA, 0.0);
        let Capture::Board { board: Some(board), .. } = capture else { panic!("not read: {capture:?}") };
        assert_eq!((board.rows.len(), screen.grabs), (6, 2));
        let capture = sampler.sample(&window, &mut screen, ARENA, 0.1);
        assert!(matches!(capture, Capture::Board { board: None, .. }), "{capture:?}");
        assert_eq!(screen.grabs, 3, "the strip alone");
        screen.open = false;
        assert!(matches!(sampler.sample(&window, &mut screen, ARENA, 0.2), Capture::Arena { panel: Panel::None, .. }));
        screen.open = true;
        let capture = sampler.sample(&window, &mut screen, ARENA, 0.3);
        assert!(matches!(capture, Capture::Board { board: Some(_), .. }), "reopened, it is read at once");
        // Mayhem has no such scoreboard.
        screen.grabs = 0;
        assert!(matches!(sampler.sample(&window, &mut screen, MAYHEM, 0.4), Capture::Seen { .. }));
    }
}
