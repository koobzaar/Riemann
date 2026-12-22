//! The Win32 questions the app asks, through winsafe's safe wrappers: which window is the
//! game, where its client area is, whether anything covers it, where the cursor is.

use std::path::PathBuf;

use riemann_vision::Rect;
use winsafe::{self as w, HPROCESS, HWND, co};

/// A window's identity as a plain value, to compare windows across threads. A handle is never
/// rebuilt from it (that needs `unsafe`); each thread asks Windows for its own handles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WindowId(pub isize);

impl WindowId {
    pub fn of(window: &HWND) -> Self {
        Self(window.ptr() as isize)
    }
}

pub fn foreground() -> Option<HWND> {
    HWND::GetForegroundWindow()
}

pub fn process_id(window: &HWND) -> u32 {
    window.GetWindowThreadProcessId().1
}

const GAME_EXE: &str = "league of legends.exe";

/// A minimized or loading game still needs the overlay. If Windows cannot confirm
/// the game is absent, defer any operation that could interrupt it.
pub fn game_running() -> bool {
    let Ok(mut processes) = w::HPROCESSLIST::CreateToolhelp32Snapshot(co::TH32CS::SNAPPROCESS, None) else {
        return true;
    };
    processes.iter_processes().any(|entry| match entry {
        Ok(process) => process.szExeFile().eq_ignore_ascii_case(GAME_EXE),
        Err(_) => true,
    })
}

/// The game's executable when `window` belongs to the game. Asked once per window that comes
/// to the foreground, never per tick.
pub fn game_exe(window: &HWND) -> Option<PathBuf> {
    // Protected and exited processes refuse to be opened: they are not the game.
    let path = HPROCESS::OpenProcess(co::PROCESS::QUERY_LIMITED_INFORMATION, false, process_id(window))
        .and_then(|process| process.QueryFullProcessImageName(co::PROCESS_NAME::WIN32))
        .ok()?;
    let is_game = path.rsplit('\\').next().is_some_and(|name| name.eq_ignore_ascii_case(GAME_EXE));
    is_game.then(|| PathBuf::from(path))
}

/// The player is in the game: a window opened now would take them out of it.
pub fn in_game() -> bool {
    foreground().is_some_and(|window| game_exe(&window).is_some())
}

/// The client area in screen pixels; `None` once the window is gone.
pub fn client_rect(window: &HWND) -> Option<Rect> {
    let size = window.GetClientRect().ok()?;
    let origin = window.ClientToScreen(w::POINT::with(0, 0)).ok()?;
    Some(Rect::new(origin.x, origin.y, origin.x.checked_add(size.right)?, origin.y.checked_add(size.bottom)?))
}

/// Layered windows that pass clicks through (Discord, Steam or GPU overlays) draw over games
/// without being windows the player uses: they do not cover the game.
fn click_through(window: &HWND) -> bool {
    let style = window.style_ex();
    style.has(co::WS_EX::TRANSPARENT) && style.has(co::WS_EX::LAYERED)
}

fn cloaked(window: &HWND) -> bool {
    matches!(window.DwmGetWindowAttribute(co::DWMWA::CLOAKED), Ok(w::DwmAttr::Cloaked(state)) if state.raw() != 0)
}

fn intersects(a: Rect, b: Rect) -> bool {
    a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom
}

/// Whether `area` (screen pixels) of the game shows the game: it is the foreground window, not
/// minimized, and no visible window above it overlaps `area`, except our overlay.
pub fn unobscured(game: &HWND, area: Rect, overlay: WindowId) -> bool {
    if foreground().as_ref() != Some(game) || game.IsIconic() {
        return false;
    }
    let mut window = match game.GetWindow(co::GW::HWNDPREV) {
        Ok(window) => window,
        Err(_) => return game.IsWindow(),
    };
    // A bound on the walk: windows reordered while walking cannot make it endless.
    for _ in 0..1024 {
        let ours = WindowId::of(&window) == overlay;
        // The cloak check asks the compositor in another process: last, for overlapping windows only.
        let covers = !ours
            && window.IsWindowVisible()
            && !window.IsIconic()
            && !click_through(&window)
            && window.GetWindowRect().is_ok_and(|r| intersects(area, Rect::new(r.left, r.top, r.right, r.bottom)))
            && !cloaked(&window);
        if covers {
            return false;
        }
        window = match window.GetWindow(co::GW::HWNDPREV) {
            Ok(above) => above,
            // The top of the order, unless the window was destroyed under the walk.
            Err(_) => return window.IsWindow(),
        };
    }
    false
}

pub fn cursor() -> Option<(i32, i32)> {
    w::GetCursorPos().ok().map(|point| (point.x, point.y))
}

/// The primary button, which is the right one when the player swapped them in Windows.
pub fn primary_button_down() -> bool {
    let swapped = w::GetSystemMetrics(co::SM::SWAPBUTTON) != 0;
    w::GetAsyncKeyState(if swapped { co::VK::RBUTTON } else { co::VK::LBUTTON })
}
