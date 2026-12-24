//! Settings changes, applied one at a time on their own thread: each is saved, then reaches the
//! engine, the windows and the tray, in the order the player made them, and no page waits on
//! the disk.

use std::sync::mpsc::Receiver;

use riemann_core::{engine::Command, view::DesignPoint};
use tauri::{AppHandle, Manager};

use super::{App, controls, locale_of};
use crate::settings::{Saver, Theme};

#[derive(Debug, Clone, PartialEq)]
pub enum Change {
    Overlay(bool),
    ToggleOverlay,
    /// A known locale code, or empty to follow Windows.
    Locale(String),
    Theme(Theme),
    Bar(DesignPoint),
}

/// Runs for the life of the app.
pub fn apply_all(app: &AppHandle, mut saver: Saver, changes: &Receiver<Change>) {
    for change in changes {
        app.state::<App>().commit(app, change, &mut saver);
    }
}

impl App {
    fn commit(&self, app: &AppHandle, change: Change, saver: &mut Saver) {
        let changed = self.store.change(|settings| match &change {
            Change::Overlay(on) => settings.overlay = *on,
            Change::ToggleOverlay => settings.overlay = !settings.overlay,
            Change::Locale(code) => settings.locale.clone_from(code),
            Change::Theme(theme) => settings.theme = *theme,
            Change::Bar(at) => settings.bar = Some(*at),
        });
        let Some(settings) = changed else { return };
        self.problems().settings = saver.save(&settings).err().map(|error| error.to_string());
        match change {
            Change::Overlay(_) | Change::ToggleOverlay => {
                self.tell(Command::Overlay(settings.overlay));
                self.tray.overlay_is(settings.overlay);
            }
            Change::Locale(_) => {
                let locale = locale_of(&settings, self.system);
                self.tell(Command::Locale(locale));
                self.tray.relabel(locale);
            }
            Change::Theme(theme) => controls::wear(app, theme),
            Change::Bar(_) => {}
        }
        self.publish();
    }
}
