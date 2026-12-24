//! What the pages ask of Rust. Errors are locale keys the page shows translated.

use std::{collections::HashMap, sync::atomic::Ordering};

use riemann_core::{
    engine::Command,
    i18n::Locale,
    view::{DesignPoint, DesignRect},
};
use serde::Deserialize;
use tauri::{AppHandle, State, WebviewWindow};

use super::{App, Change, bridge::Snapshot, controls};
use crate::settings::Theme;

/// A script error with its stack, cut there.
const MAX_MESSAGE: usize = 1000;

/// The latest outputs, for a page that loads after they were emitted.
#[tauri::command]
pub fn snapshot(app: State<'_, App>) -> Snapshot {
    app.bridge.snapshot()
}

/// The current locale's strings, for the pages' fixed labels.
#[tauri::command]
pub fn strings(app: State<'_, App>) -> HashMap<&'static str, &'static str> {
    app.locale().strings()
}

/// Every augment of the match being played, as `(id, name)`, for the player to pick from.
#[tauri::command]
pub fn augments(app: State<'_, App>) -> Vec<(String, String)> {
    let mode = app.bridge.snapshot().controls.and_then(|controls| controls.mode);
    let catalog = mode.and_then(|mode| app.runtime.catalog.cached(mode));
    catalog.map(|catalog| catalog.augment_choices(app.locale().backend())).unwrap_or_default()
}

/// How tall the controls page is, in physical pixels.
#[tauri::command]
pub fn fit(window: WebviewWindow, height: f64) {
    if window.label() == super::CONTROLS {
        controls::report("fit", controls::fit(&window, height));
    }
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum UiCommand {
    Overlay {
        on: bool,
    },
    TogglePanel,
    /// The player's reading of the title of a card, named as `AskedCard::card` gives it.
    Correct {
        card: String,
        text: String,
    },
    /// An id, or what the player typed.
    AddAugment {
        text: String,
    },
    RemoveAugment {
        id: String,
    },
    SelectBuild {
        ids: Vec<String>,
    },
    SwitchBuild,
    /// The item the player wants next; without one, the backend's again.
    Want {
        item: Option<String>,
    },
    Locale {
        code: String,
    },
    Theme {
        theme: Theme,
    },
    /// The Build bar's new spot, in design px.
    Bar {
        x: f64,
        y: f64,
    },
    Quit,
}

/// Never waits: the engine and the settings worker take it from a queue.
#[tauri::command]
pub fn send(handle: AppHandle, app: State<'_, App>, command: UiCommand) -> Result<(), &'static str> {
    match command {
        UiCommand::Overlay { on } => app.apply(Change::Overlay(on)),
        UiCommand::TogglePanel => app.send(Command::TogglePanel),
        UiCommand::Correct { card, text } => {
            app.send(Command::Correct { card: card.parse().map_err(|_| "error.card")?, text })
        }
        UiCommand::AddAugment { text } => app.send(Command::AddAugment(text)),
        UiCommand::RemoveAugment { id } => app.send(Command::RemoveAugment(id)),
        UiCommand::SelectBuild { ids } => app.send(Command::SelectBuild(ids)),
        UiCommand::SwitchBuild => app.send(Command::SwitchBuild),
        UiCommand::Want { item } => app.send(Command::Want(item)),
        UiCommand::Locale { code } if code.is_empty() || Locale::available().any(|(known, _)| known == code) => {
            app.apply(Change::Locale(code))
        }
        UiCommand::Locale { .. } => Err("error.locale"),
        UiCommand::Theme { theme } => app.apply(Change::Theme(theme)),
        UiCommand::Bar { x, y } => app.apply(Change::Bar(DesignPoint { x, y }.on_stage().ok_or("error.bar")?)),
        UiCommand::Quit => {
            handle.exit(0);
            Ok(())
        }
    }
}

/// The overlay page's regions, in design px: the mouse is taken only over `clicks`, and the
/// cursor reported only over `hovers`.
#[tauri::command]
pub fn regions(app: State<'_, App>, clicks: Vec<DesignRect>, hovers: Vec<DesignRect>) -> Result<(), &'static str> {
    app.runtime.shared.set_regions(clicks, hovers).map_err(|error| {
        log::warn!("regions: {error}");
        "error.regions"
    })
}

/// The overlay page loaded and runs: only now may the window cover the game. A page that
/// failed to load never calls this, so its error stays a pixel wide.
#[tauri::command]
pub fn overlay_ready(app: State<'_, App>, window: WebviewWindow) {
    if window.label() == super::OVERLAY {
        app.overlay.loaded();
    }
}

/// The overlay page's answer to a `pulse`.
#[tauri::command]
pub fn overlay_alive(app: State<'_, App>, window: WebviewWindow) {
    if window.label() == super::OVERLAY {
        app.overlay.alive();
    }
}

/// What failed in a page's script, for the log.
#[tauri::command]
pub fn page_error(window: WebviewWindow, message: String) {
    log::warn!("{} page: {}", window.label(), message.chars().take(MAX_MESSAGE).collect::<String>());
}

/// A drag of the Build bar started or ended: while it lasts the overlay keeps the mouse, and a
/// release outside the page ends it too.
#[tauri::command]
pub fn drag(app: State<'_, App>, active: bool) {
    app.runtime.shared.dragging.store(active, Ordering::Release);
}
