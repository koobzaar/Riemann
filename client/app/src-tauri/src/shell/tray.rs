//! The tray icon: Show controls · Overlay on/off · Quit. A left click shows the controls.

use riemann_core::i18n::Locale;
use tauri::{
    AppHandle, Manager, Wry,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

use super::{App, Change};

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
    items: [MenuItem<Wry>; 3],
}

impl std::fmt::Debug for Tray {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Tray").finish_non_exhaustive()
    }
}

pub fn build(app: &AppHandle, locale: Locale) -> tauri::Result<Tray> {
    let item = |item: Item| MenuItem::with_id(app, item.id(), item.label(locale), true, None::<&str>);
    let tray = Tray { items: [item(Item::Show)?, item(Item::Overlay)?, item(Item::Quit)?] };
    let [show, overlay, quit] = &tray.items;
    let menu = Menu::with_items(app, &[show, overlay, quit])?;
    let mut builder = TrayIconBuilder::with_id("riemann")
        .tooltip("Riemann")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match Item::of(event.id().as_ref()) {
            Some(Item::Show) => super::show_controls(app),
            Some(Item::Overlay) => {
                if let Err(key) = app.state::<App>().apply(Change::ToggleOverlay) {
                    eprintln!("tray overlay: {key}");
                }
            }
            Some(Item::Quit) => app.exit(0),
            None => eprintln!("tray: no item {:?}", event.id()),
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                super::show_controls(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(tray)
}

impl Tray {
    pub fn relabel(&self, locale: Locale) {
        for (menu_item, item) in self.items.iter().zip(Item::ALL) {
            if let Err(error) = menu_item.set_text(item.label(locale)) {
                eprintln!("tray label: {error}");
            }
        }
    }
}
