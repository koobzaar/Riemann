//! The tray icon: Open · Show over the game, checked while it is on · Quit. A left click opens the
//! controls window; the mouse over it tells what Riemann is doing.

use riemann_core::{engine::Controls, i18n::Locale};
use tauri::{
    AppHandle, Manager, Wry,
    menu::{CheckMenuItem, Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

use super::{App, Change, controls};

const ID: &str = "riemann";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Item {
    Show,
    Overlay,
    Quit,
}

impl Item {
    const ALL: [Self; 3] = [Self::Show, Self::Overlay, Self::Quit];

    const fn id(self) -> &'static str {
        match self {
            Self::Show => "show",
            Self::Overlay => "overlay",
            Self::Quit => "quit",
        }
    }

    fn of(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|item| item.id() == id)
    }

    fn label(self, locale: Locale) -> &'static str {
        locale.t(match self {
            Self::Show => "tray.show",
            Self::Overlay => "tray.overlay",
            Self::Quit => "tray.quit",
        })
    }
}

pub struct Tray {
    show: MenuItem<Wry>,
    overlay: CheckMenuItem<Wry>,
    quit: MenuItem<Wry>,
}

impl std::fmt::Debug for Tray {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Tray").finish_non_exhaustive()
    }
}

pub fn build(app: &AppHandle, locale: Locale, overlay_on: bool) -> tauri::Result<Tray> {
    let item = |item: Item| MenuItem::with_id(app, item.id(), item.label(locale), true, None::<&str>);
    let (id, label) = (Item::Overlay.id(), Item::Overlay.label(locale));
    let overlay = CheckMenuItem::with_id(app, id, label, true, overlay_on, None::<&str>)?;
    let tray = Tray { show: item(Item::Show)?, overlay, quit: item(Item::Quit)? };
    let menu = Menu::with_items(app, &[&tray.show, &tray.overlay, &tray.quit])?;
    let mut builder = TrayIconBuilder::with_id(ID)
        .tooltip("Riemann")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match Item::of(event.id().as_ref()) {
            Some(Item::Show) => controls::show(app),
            Some(Item::Overlay) => {
                let app = app.state::<App>();
                if let Err(key) = app.apply(Change::ToggleOverlay) {
                    log::warn!("tray overlay: {key}");
                    // The click flipped the mark already.
                    app.tray.overlay_is(app.store.get().overlay);
                }
            }
            Some(Item::Quit) => app.exit(0),
            None => log::warn!("tray: no item {:?}", event.id()),
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                controls::show(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(tray)
}

/// Handed to the main thread: the icon would keep the caller, the engine, waiting for it.
pub fn tell(app: &AppHandle, text: String) {
    let Some(icon) = app.tray_by_id(ID) else { return };
    let told = app.run_on_main_thread(move || {
        if let Err(error) = icon.set_tooltip(Some(text)) {
            log::warn!("tray tooltip: {error}");
        }
    });
    if let Err(error) = told {
        log::warn!("tray tooltip: {error}");
    }
}

/// `Riemann is on` and what it is doing.
pub fn text(locale: Locale, controls: &Controls) -> String {
    if !controls.overlay {
        return format!("{}\n{}", locale.t("controls.off"), locale.t("controls.off_hint"));
    }
    let doing = match (&controls.message, &controls.champion) {
        (Some(message), _) => &message.text,
        (None, Some(champion)) => &champion.name,
        (None, None) => return locale.t("controls.on").to_owned(),
    };
    format!("{}\n{doing}", locale.t("controls.on"))
}

impl Tray {
    pub fn relabel(&self, locale: Locale) {
        for item in Item::ALL {
            let label = item.label(locale);
            let labelled = match item {
                Item::Show => self.show.set_text(label),
                Item::Overlay => self.overlay.set_text(label),
                Item::Quit => self.quit.set_text(label),
            };
            if let Err(error) = labelled {
                log::warn!("tray label: {error}");
            }
        }
    }

    pub fn overlay_is(&self, on: bool) {
        if let Err(error) = self.overlay.set_checked(on) {
            log::warn!("tray overlay mark: {error}");
        }
    }
}
