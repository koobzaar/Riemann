//! The overlay window: transparent, on top, never focused, click-through except over the
//! page's clickable regions, and excluded from screen capture (our capture never sees it).

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use riemann_core::view::DesignPoint;
use riemann_vision::Rect;
use tauri::{
    AppHandle, Emitter, PhysicalPosition, PhysicalSize, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
    webview::PageLoadEvent,
};

use super::OVERLAY;
use crate::{runtime::Overlay, win::WindowId};

#[derive(Debug)]
pub struct OverlayWindow {
    window: WebviewWindow,
    id: WindowId,
    /// The page said it loaded: until then the window stays one pixel, so a page that fails
    /// (a browser error page) never covers the game.
    ready: Arc<AtomicBool>,
    /// The page answered since the last `answered`.
    alive: AtomicBool,
}

impl OverlayWindow {
    /// Built visible and never hidden: Tauri resets the capture exclusion when a window is
    /// shown again, and the overlay could turn into a black box over the game. An empty page
    /// is how it shows nothing.
    pub fn build(app: &AppHandle, initial_page: WebviewUrl) -> tauri::Result<Self> {
        let ready = Arc::new(AtomicBool::new(false));
        let loading = Arc::clone(&ready);
        let window = WebviewWindowBuilder::new(app, OVERLAY, initial_page)
            .title("Riemann overlay")
            .transparent(true)
            .decorations(false)
            .shadow(false)
            .resizable(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .focusable(false)
            .focused(false)
            .content_protected(true)
            .inner_size(1.0, 1.0)
            .position(0.0, 0.0)
            .visible(true)
            // Any load, a reload included, shrinks it until the new page says it is ready.
            .on_page_load(move |window, payload| {
                if payload.event() == PageLoadEvent::Started {
                    loading.store(false, Ordering::SeqCst);
                    collapse(&window);
                }
            })
            .build()?;
        window.set_ignore_cursor_events(true)?;
        let id = WindowId(window.hwnd()?.0 as isize);
        Ok(Self { window, id, ready, alive: AtomicBool::new(false) })
    }

    pub fn navigate(&self, url: Url) -> tauri::Result<()> {
        self.window.navigate(url)
    }

    /// The page loaded (`overlay_ready`): the tracker places it over the game on its next tick.
    pub fn loaded(&self) {
        self.ready.store(true, Ordering::SeqCst);
    }

    /// Asks the page for a sign of life, which comes through `alive`.
    pub fn ask(&self) {
        report("pulse", self.window.emit_to(OVERLAY, "pulse", ()));
    }

    pub fn alive(&self) {
        self.alive.store(true, Ordering::SeqCst);
    }

    pub fn answered(&self) -> bool {
        self.alive.swap(false, Ordering::SeqCst)
    }

    pub fn reload(&self) {
        report("reload", self.window.reload());
    }
}

fn collapse(window: &WebviewWindow) {
    report("collapse size", window.set_size(PhysicalSize::new(1, 1)));
    report("collapse position", window.set_position(PhysicalPosition::new(0, 0)));
}

fn report(what: &str, result: tauri::Result<()>) -> bool {
    result.map_err(|error| log::warn!("overlay {what}: {error}")).is_ok()
}

impl Overlay for OverlayWindow {
    fn id(&self) -> WindowId {
        self.id
    }

    fn ready(&self) -> bool {
        self.ready.load(Ordering::SeqCst)
    }

    fn place(&self, client: Rect) -> bool {
        if !self.ready() {
            return false;
        }
        let (Ok(width), Ok(height)) = (u32::try_from(client.width()), u32::try_from(client.height())) else {
            return false;
        };
        // Each step runs even when one before it failed; any failure places it again later.
        let moved = report("position", self.window.set_position(PhysicalPosition::new(client.left, client.top)));
        let sized = report("size", self.window.set_size(PhysicalSize::new(width, height)));
        let on_top = report("on top", self.window.set_always_on_top(true));
        width > 0 && height > 0 && moved && sized && on_top
    }

    fn interactive(&self, on: bool) -> bool {
        report("cursor events", self.window.set_ignore_cursor_events(!on))
    }

    fn cursor(&self, at: Option<DesignPoint>) {
        report("cursor", self.window.emit_to(OVERLAY, "cursor", at));
    }
}
