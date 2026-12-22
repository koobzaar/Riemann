//! The Tauri shell: the two windows, the tray, the pages' commands, and the app state that
//! ties the settings to the running engine.

mod bridge;
mod changes;
mod commands;
mod info;
mod overlay;
mod pulse;
mod tray;
mod updates;

use std::{
    error::Error,
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        mpsc::{self, SyncSender, TrySendError},
    },
};

use riemann_core::{
    engine::{Command, Engine, Event},
    i18n::Locale,
    source::{Backend, TitleReader},
};
use riemann_sources::registry;
use tauri::{AppHandle, Manager, Url, WebviewUrl, WebviewWindowBuilder, WindowEvent};

pub use self::changes::Change;
use self::{bridge::Bridge, info::Info, overlay::OverlayWindow};
use crate::{
    files,
    runtime::{self, Inputs, NoReader, Runtime, Swap},
    settings::{self, Saver, Settings, SettingsError, Store},
};

const OVERLAY: &str = "overlay";
const CONTROLS: &str = "controls";
/// Changes the player makes faster than a settings file is written wait here.
const CHANGE_CAPACITY: usize = 16;

/// What the player should know about: one slot per source, so a fixed problem goes away.
#[derive(Debug, Default)]
struct Problems {
    /// The Windows display languages could not be read.
    system: Option<String>,
    /// The settings file could not be read or saved.
    settings: Option<String>,
}

pub struct App {
    store: Store,
    /// The locale of the Windows display languages, for settings that name none.
    system: Locale,
    runtime: Runtime,
    bridge: Arc<Bridge>,
    backend: Arc<Swap<dyn Backend>>,
    problems: Mutex<Problems>,
    tray: tray::Tray,
    changes: SyncSender<Change>,
    overlay: Arc<OverlayWindow>,
}

impl App {
    fn locale(&self) -> Locale {
        locale_of(&self.store.get(), self.system)
    }

    /// A page's command, refused (as a locale key) rather than waited on when the engine is
    /// behind.
    fn send(&self, command: Command) -> Result<(), &'static str> {
        refused(self.runtime.events.try_send(Event::Command(command)))
    }

    /// The settings worker's command, which waits its turn.
    fn tell(&self, command: Command) {
        if self.runtime.events.send(Event::Command(command)).is_err() {
            log::warn!("the engine stopped");
        }
    }

    /// Queues a settings change; the settings worker applies it.
    pub fn apply(&self, change: Change) -> Result<(), &'static str> {
        refused(self.changes.try_send(change))
    }

    fn problems(&self) -> MutexGuard<'_, Problems> {
        self.problems.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Republishes the app's state to both pages.
    fn publish(&self) {
        let problems = {
            let problems = self.problems();
            problems.system.iter().chain(&problems.settings).cloned().collect()
        };
        let settings = self.store.get();
        self.bridge.set_info(Info::new(&settings, locale_of(&settings, self.system), problems));
    }
}

fn refused<T>(sent: Result<(), TrySendError<T>>) -> Result<(), &'static str> {
    match sent {
        Ok(()) => Ok(()),
        Err(TrySendError::Full(_)) => Err("error.busy"),
        Err(TrySendError::Disconnected(_)) => Err("error.stopped"),
    }
}

fn locale_of(settings: &Settings, system: Locale) -> Locale {
    if settings.locale.is_empty() { system } else { Locale::get(&settings.locale) }
}

pub fn show_controls(app: &AppHandle) {
    let Some(window) = app.get_webview_window(CONTROLS) else { return };
    for (what, result) in [("show", window.show()), ("unminimize", window.unminimize()), ("focus", window.set_focus())]
    {
        if let Err(error) = result {
            log::warn!("controls {what}: {error}");
        }
    }
}

/// What `settings::open` found, handed to the setup.
type Opened = (Store, Saver, Option<SettingsError>);

fn setup(app: &mut tauri::App, (store, saver, settings_error): Opened) -> Result<(), Box<dyn Error>> {
    let handle = app.handle().clone();
    let settings = store.get();
    let mut problems = Problems { settings: settings_error.map(|error| error.to_string()), system: None };
    let system = match registry::display_languages() {
        Ok(languages) => Locale::matching(languages.iter().map(String::as_str)),
        Err(error) => {
            problems.system = Some(error.to_string());
            Locale::matching([])
        }
    };
    let locale = locale_of(&settings, system);

    let game = registry::game(&settings.game)?;
    let match_file = files::folder().map(|folder| folder.join("match.json"));
    let engine = Engine::new(locale, game.crit_unit(), settings.overlay)
        .resuming(match_file.as_deref().and_then(runtime::load_match));
    let backend: Arc<Swap<dyn Backend>> =
        Arc::new(Swap::new(registry::backend(&settings.backend, &settings.backend_key)));
    let reader: Arc<Swap<dyn TitleReader>> = Arc::new(Swap::new(Arc::new(NoReader("loading".into()))));
    // Embedded pages can invoke a command while WebView2 creates the next window.
    // Start both on a blank page and navigate once every command can see App.
    let blank = WebviewUrl::External(Url::parse("about:blank")?);
    let overlay = Arc::new(OverlayWindow::build(&handle, blank.clone())?);
    let controls = WebviewWindowBuilder::new(&handle, CONTROLS, blank)
        .title("Riemann")
        .inner_size(440.0, 700.0)
        .min_inner_size(380.0, 480.0)
        .visible(false)
        // Hidden, its page would still ask for the focus: a start in the middle of a match took
        // the player out of the game.
        .focused(false)
        .build()?;
    let bridge = Arc::new(Bridge::new(handle.clone()));
    // The engine names the titles' language on its first step; the reader loads then.
    let inputs = Inputs {
        game,
        frames: registry::frames(),
        backend: Arc::clone(&backend),
        reader,
        build_reader: registry::reader,
        match_file,
    };
    let runtime =
        runtime::start(engine, inputs, Arc::clone(&bridge), Arc::clone(&overlay) as Arc<dyn runtime::Overlay>)?;
    let tray = tray::build(&handle, locale, settings.overlay)?;
    let (changes, pending) = mpsc::sync_channel(CHANGE_CAPACITY);
    app.manage(App {
        store,
        system,
        runtime,
        bridge: Arc::clone(&bridge),
        backend,
        problems: Mutex::new(problems),
        tray,
        changes,
        overlay: Arc::clone(&overlay),
    });
    app.state::<App>().publish();
    let origin = match app.config().build.dev_url.as_ref().filter(|_| tauri::is_dev()) {
        Some(url) => url.clone(),
        None => Url::parse("http://tauri.localhost/")?,
    };
    overlay.navigate(origin.join("overlay.html")?)?;
    controls.navigate(origin.join("controls.html")?)?;
    if !tauri::is_dev() {
        updates::start(handle.clone())?;
    }
    runtime::spawn("settings", &bridge, move || changes::apply_all(&handle, saver, &pending))?;
    let watcher = Arc::clone(&bridge);
    runtime::spawn("pulse", &bridge, move || pulse::watch(&overlay, &watcher))?;
    log::info!("Riemann {} started", app.package_info().version);
    Ok(())
}

pub fn run() -> tauri::Result<()> {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if !crate::win::in_game() {
                show_controls(app);
            }
        }))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            commands::snapshot,
            commands::strings,
            commands::send,
            commands::regions,
            commands::drag,
            commands::overlay_ready,
            commands::overlay_alive,
            commands::page_error,
        ])
        .setup(|app| setup(app, settings::open()))
        .on_window_event(|window, event| {
            let WindowEvent::CloseRequested { api, .. } = event else { return };
            match window.label() {
                // Closing the controls hides them: the tray keeps the app running.
                CONTROLS => {
                    api.prevent_close();
                    if let Err(error) = window.hide() {
                        log::warn!("controls hide: {error}");
                    }
                }
                // Alt+F4 over the game must not destroy the overlay for the rest of the session.
                OVERLAY => api.prevent_close(),
                other => log::warn!("close of an unknown window {other}"),
            }
        })
        .run(tauri::generate_context!())
}
