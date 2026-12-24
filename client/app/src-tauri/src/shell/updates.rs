//! Signed Windows updates run off the engine thread and wait out matches.

use std::{io, thread, time::Duration};

use tauri::{AppHandle, Manager};
use tauri_plugin_updater::UpdaterExt;

use super::{CONTROLS, controls, launch};
use crate::win;

const CHECK_INTERVAL: Duration = Duration::from_secs(30 * 60);
const BUSY_INTERVAL: Duration = Duration::from_secs(60);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(90);

pub(super) fn start(app: AppHandle) -> io::Result<()> {
    thread::Builder::new().name("updates".into()).spawn(move || {
        loop {
            let delay = match tauri::async_runtime::block_on(check(&app)) {
                Ok(delay) => delay,
                Err(error) => {
                    log::warn!("update: {error}");
                    CHECK_INTERVAL
                }
            };
            thread::sleep(delay);
        }
    })?;
    Ok(())
}

/// Installing ends Riemann for some seconds: not during a game, nor while the player is at its window.
fn busy(app: &AppHandle) -> bool {
    win::game_running() || app.get_webview_window(CONTROLS).is_some_and(|window| window.is_focused().unwrap_or(true))
}

async fn check(app: &AppHandle) -> tauri_plugin_updater::Result<Duration> {
    if busy(app) {
        return Ok(BUSY_INTERVAL);
    }
    let updater = app.updater_builder().timeout(REQUEST_TIMEOUT).build()?;
    let Some(update) = updater.check().await? else {
        return Ok(CHECK_INTERVAL);
    };
    let bytes = update.download(|_, _| {}, || {}).await?;
    // Installing exits Riemann on Windows. A game may have started during the download.
    if busy(app) {
        return Ok(BUSY_INTERVAL);
    }
    launch::restarting(controls::is_open(app));
    let installed = update.install(bytes);
    launch::stayed();
    installed.map(|()| CHECK_INTERVAL)
}
