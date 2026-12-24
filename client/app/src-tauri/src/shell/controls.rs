//! The controls window: as tall as its page, in the player's theme.

use tauri::{
    AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder, window::Color,
};

use super::{CONTROLS, launch::Opening};
use crate::settings::Theme;

const WIDTH: f64 = 440.0;
/// The page outside a match. It tells its height as soon as it is there (`fit`).
const HEIGHT: f64 = 340.0;

/// What is seen until the page is drawn: its `--panel`.
fn background(theme: Theme) -> Color {
    match theme {
        Theme::Dark => Color(0x17, 0x18, 0x1b, 0xff),
        Theme::Light => Color(0xfa, 0xfa, 0xfc, 0xff),
    }
}

fn native(theme: Theme) -> tauri::Theme {
    match theme {
        Theme::Dark => tauri::Theme::Dark,
        Theme::Light => tauri::Theme::Light,
    }
}

pub fn build(app: &AppHandle, page: WebviewUrl, theme: Theme, opening: Opening) -> tauri::Result<WebviewWindow> {
    WebviewWindowBuilder::new(app, CONTROLS, page)
        .title("Riemann")
        .inner_size(WIDTH, HEIGHT)
        .resizable(false)
        .maximizable(false)
        .center()
        .theme(Some(native(theme)))
        .background_color(background(theme))
        .visible(opening != Opening::Hidden)
        // Even hidden, its page would ask for the focus: a start in the middle of a match took
        // the player out of the game.
        .focused(opening == Opening::Focused)
        .build()
}

pub fn show(app: &AppHandle) {
    let Some(window) = app.get_webview_window(CONTROLS) else { return };
    report("show", window.show());
    report("unminimize", window.unminimize());
    report("focus", window.set_focus());
}

pub fn is_open(app: &AppHandle) -> bool {
    app.get_webview_window(CONTROLS).is_some_and(|window| window.is_visible().unwrap_or(false))
}

pub fn wear(app: &AppHandle, theme: Theme) {
    let Some(window) = app.get_webview_window(CONTROLS) else { return };
    report("theme", window.set_theme(Some(native(theme))));
    report("background", window.set_background_color(Some(background(theme))));
}

/// The page is `height` physical pixels tall. More than the screen has is scrolled.
pub fn fit(window: &WebviewWindow, height: f64) -> tauri::Result<()> {
    let Some(monitor) = window.current_monitor()?.filter(|_| height.is_finite() && height >= 1.0) else {
        return Ok(());
    };
    if window.is_minimized()? {
        return Ok(());
    }
    let (inner, area) = (window.inner_size()?, monitor.work_area());
    let frame = window.outer_size()?.height.saturating_sub(inner.height);
    let height = (height.ceil() as u32).min(area.size.height.saturating_sub(frame));
    if height == inner.height {
        return Ok(());
    }
    window.set_size(PhysicalSize::new(inner.width, height))?;
    let at = window.outer_position()?;
    let below =
        i64::from(at.y) + i64::from(height + frame) - (i64::from(area.position.y) + i64::from(area.size.height));
    if let Some(up) = i32::try_from(below).ok().filter(|below| *below > 0) {
        window.set_position(PhysicalPosition::new(at.x, at.y - up))?;
    }
    Ok(())
}

pub fn report(what: &str, result: tauri::Result<()>) {
    if let Err(error) = result {
        log::warn!("controls {what}: {error}");
    }
}
