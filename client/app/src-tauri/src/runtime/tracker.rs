//! The window tracker (30 Hz): which window is the game and the language it shows, whether it
//! has the focus, where its client area is (the overlay follows it), and where the cursor is
//! over the overlay.

use std::{
    path::Path,
    sync::{PoisonError, atomic::Ordering, mpsc::SyncSender},
    thread,
    time::{Duration, Instant},
};

use riemann_core::{
    engine::{Event, Window},
    i18n::Locale,
    view::{DesignPoint, DesignRect},
};
use riemann_sources::riot_settings;
use riemann_vision::Rect;
use winsafe::HWND;

use super::{Overlay, Shared};
use crate::win::{self, WindowId};

const PERIOD: Duration = Duration::from_millis(33);

/// The last League window seen in the foreground.
#[derive(Debug)]
struct Game {
    window: HWND,
    pid: u32,
    /// Counts game clients across the app's life: a new window or process is a new one.
    id: u64,
    language: Option<Locale>,
}

/// Whether the drag of a block goes on. Windows tells of a release the page never hears of, but
/// only if it told of the press: under some anti-cheats it tells of no button in the game, and
/// then the page alone ends the drag.
#[derive(Debug, Default)]
struct Drag {
    told: bool,
}

impl Drag {
    fn goes_on(&mut self, dragging: bool, button_down: bool) -> bool {
        self.told = dragging && (self.told || button_down);
        dragging && (button_down || !self.told)
    }
}

#[derive(Debug, Default)]
struct Tracker {
    game: Option<Game>,
    games: u64,
    /// The foreground window last asked whether it is the game, with its process: a handle
    /// value that comes back as another window is asked again.
    checked: Option<(WindowId, u32)>,
    sent: Option<Option<Window>>,
    placed: Option<Rect>,
    interactive: bool,
    drag: Drag,
    /// The hover region under the cursor.
    hovered: Option<DesignRect>,
    pressed: bool,
    /// Windows told of a mouse button in this game, so it will tell of the pick.
    clicks: bool,
    pointed: Option<DesignPoint>,
}

/// Runs until the engine is gone.
pub fn track(shared: &Shared, overlay: &dyn Overlay, events: &SyncSender<Event>) {
    let mut tracker = Tracker::default();
    loop {
        let started = Instant::now();
        let window = tracker.follow_game(shared);
        if tracker.sent != Some(window) {
            if events.send(Event::Window(window)).is_err() {
                return;
            }
            tracker.sent = Some(window);
        }
        let client = tracker
            .game
            .as_ref()
            .filter(|_| window.is_some_and(|w| w.focused))
            .and_then(|game| win::client_rect(&game.window).filter(|r| r.width() > 0 && r.height() > 0));
        tracker.cover(overlay, client);
        if let Some(event) = tracker.point(shared, overlay, client)
            && events.send(event).is_err()
        {
            return;
        }
        thread::sleep(PERIOD.saturating_sub(started.elapsed()));
    }
}

impl Tracker {
    /// Placed again on return: the game may have moved, or another window taken the top. A
    /// reloading page shrank the window, so it is placed again once the page is ready.
    fn cover(&mut self, overlay: &dyn Overlay, client: Option<Rect>) {
        if !overlay.ready() {
            self.placed = None;
        }
        match client {
            Some(client) if self.placed != Some(client) => {
                self.placed = overlay.place(client).then_some(client);
            }
            Some(_) => {}
            None => self.placed = None,
        }
    }

    /// The game keeps being the game while another window has the focus; a League window in
    /// the foreground replaces it. A new window or process is a new game client.
    fn follow_game(&mut self, shared: &Shared) -> Option<Window> {
        // A closed window's handle value can come back as another window: the process tells.
        if self.game.as_ref().is_some_and(|game| !game.window.IsWindow() || win::process_id(&game.window) != game.pid) {
            self.game = None;
        }
        let foreground = win::foreground();
        let focused = foreground.as_ref().map(WindowId::of);
        let seen = foreground.as_ref().map(|window| (WindowId::of(window), win::process_id(window)));
        if let Some(window) = foreground.filter(|_| self.checked != seen) {
            self.checked = seen;
            let known = self.game.as_ref().map(|game| (WindowId::of(&game.window), game.pid));
            if known != seen
                && let Some((_, pid)) = seen
                && win::is_game(&window)
            {
                self.games += 1;
                self.clicks = false;
                let language = win::exe(&window).and_then(|exe| language(&exe));
                self.game = Some(Game { window, pid, id: self.games, language });
            }
        }
        let id = self.game.as_ref().map_or(0, |game| WindowId::of(&game.window).0);
        shared.game.store(id, Ordering::Release);
        self.game.as_ref().map(|game| Window {
            id: game.id,
            focused: focused == Some(WindowId::of(&game.window)) && !game.window.IsIconic(),
            language: game.language,
        })
    }

    /// Takes the mouse only over a clickable region (or while a block is dragged), and tells the
    /// page of the hover region under the cursor, so hovering never takes input from the game.
    fn point(&mut self, shared: &Shared, overlay: &dyn Overlay, client: Option<Rect>) -> Option<Event> {
        self.clicks = self.clicks || client.is_some() && win::any_button_down();
        let shown = shared.shown.load(Ordering::Acquire);
        let offer = shared.offer.load(Ordering::Acquire);
        let at = client.filter(|_| shown || offer).and_then(|client| {
            let (x, y) = win::cursor()?;
            let inside = x >= client.left && x < client.right && y >= client.top && y < client.bottom;
            let size = riemann_vision::Size::new(client.width().unsigned_abs(), client.height().unsigned_abs());
            inside.then(|| DesignPoint::of(x - client.left, y - client.top, size))
        });
        // A page that loads again forgot its drag, and would keep the player's mouse.
        let asked = shared.dragging.load(Ordering::Acquire);
        let dragging = self.drag.goes_on(asked && overlay.ready(), asked && win::primary_button_down());
        if asked && !dragging {
            shared.dragging.store(false, Ordering::Release);
        }
        let (over_click, hover) = at.map_or((false, None), |point| {
            let regions = shared.regions.lock().unwrap_or_else(PoisonError::into_inner);
            let over = |rects: &[DesignRect]| rects.iter().copied().find(|r| r.contains(point));
            (over(&regions.clicks).is_some(), over(&regions.hovers).filter(|_| shown).map(|region| (region, point)))
        });
        let interactive = shown && (over_click || dragging);
        if interactive != self.interactive && overlay.interactive(interactive) {
            self.interactive = interactive;
        }
        self.hover(overlay, hover);
        // Observed only while cards are on offer in the focused game, which keeps the input.
        let pressed = at.is_some() && !interactive && offer && win::primary_button_down();
        let rising = pressed && !self.pressed;
        self.pressed = pressed;
        if rising {
            return at.map(Event::Press);
        }
        let pointed = at.filter(|_| offer && !self.clicks);
        let moved = pointed != self.pointed;
        self.pointed = pointed;
        moved.then_some(Event::Point(pointed))
    }

    /// The page hears of the cursor only when it goes over another region: each message wakes the
    /// web view, and the shop is one large region.
    fn hover(&mut self, overlay: &dyn Overlay, over: Option<(DesignRect, DesignPoint)>) {
        let region = over.map(|(region, _)| region);
        if region != self.hovered {
            overlay.cursor(over.map(|(_, point)| point));
            self.hovered = region;
        }
    }
}

/// The game's language when its install says one the client has; the player's otherwise.
fn language(game_exe: &Path) -> Option<Locale> {
    match riot_settings::game_language(game_exe) {
        Ok(tag) => tag.and_then(|tag| Locale::for_language(&tag.replace('_', "-"))),
        Err(error) => {
            log::warn!("game language: {error}");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    };

    use super::*;

    /// Places only when ready, as `OverlayWindow` does, and records each covering.
    #[derive(Default)]
    struct Page {
        ready: AtomicBool,
        covered: Mutex<Vec<Rect>>,
        cursors: Mutex<Vec<Option<DesignPoint>>>,
    }

    impl Overlay for Page {
        fn id(&self) -> WindowId {
            WindowId(1)
        }

        fn ready(&self) -> bool {
            self.ready.load(Ordering::SeqCst)
        }

        fn place(&self, client: Rect) -> bool {
            if self.ready() {
                self.covered.lock().expect("unpoisoned").push(client);
            }
            self.ready()
        }

        fn interactive(&self, _: bool) -> bool {
            true
        }

        fn cursor(&self, at: Option<DesignPoint>) {
            self.cursors.lock().expect("unpoisoned").push(at);
        }
    }

    #[test]
    fn the_page_is_woken_once_for_each_region_the_cursor_goes_over() {
        let page = Page::default();
        let mut tracker = Tracker::default();
        let region = |top: f64| DesignRect { left: 0.0, top, right: 100.0, bottom: top + 50.0 };
        let at = |y: f64| DesignPoint { x: 10.0, y };
        let moves = [
            Some((region(0.0), at(5.0))),
            Some((region(0.0), at(45.0))),
            Some((region(50.0), at(55.0))),
            None,
            None,
            Some((region(50.0), at(60.0))),
            // The page moved its regions under a cursor that stays.
            Some((region(40.0), at(60.0))),
        ];
        for over in moves {
            tracker.hover(&page, over);
        }
        let told = [Some(at(5.0)), Some(at(55.0)), None, Some(at(60.0)), Some(at(60.0))];
        assert_eq!(*page.cursors.lock().expect("unpoisoned"), told);
    }

    #[test]
    fn a_drag_goes_on_where_windows_tells_of_no_button_and_ends_with_the_release_it_tells_of() {
        let mut drag = Drag::default();
        assert!((0..90).all(|_| drag.goes_on(true, false)), "an anti-cheat hides the button from Windows");
        assert!(!drag.goes_on(false, false), "the page heard the release");

        assert!(drag.goes_on(true, true) && drag.goes_on(true, true));
        assert!(!drag.goes_on(true, false), "released outside the page");
        drag.goes_on(false, false);
        assert!(drag.goes_on(true, false), "the next drag starts afresh");
    }

    #[test]
    fn a_page_that_never_loads_never_covers_the_game_and_a_reload_covers_it_again_once_ready() {
        let page = Page::default();
        let game = Rect::new(0, 0, 2560, 1440);
        let mut tracker = Tracker::default();
        for _ in 0..3 {
            tracker.cover(&page, Some(game));
        }
        assert!(page.covered.lock().expect("unpoisoned").is_empty(), "an error page stays a pixel wide");

        page.ready.store(true, Ordering::SeqCst);
        tracker.cover(&page, Some(game));
        tracker.cover(&page, Some(game));
        assert_eq!(*page.covered.lock().expect("unpoisoned"), [game], "covered once the page runs");

        page.ready.store(false, Ordering::SeqCst);
        tracker.cover(&page, Some(game));
        page.ready.store(true, Ordering::SeqCst);
        tracker.cover(&page, Some(game));
        assert_eq!(*page.covered.lock().expect("unpoisoned"), [game, game], "the reloaded page covers it again");
    }
}
