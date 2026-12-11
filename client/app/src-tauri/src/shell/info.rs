//! The app's own state for the pages: what the settings chose.

use riemann_core::{i18n::Locale, view::DesignPoint};
use serde::Serialize;

use crate::settings::Settings;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LocaleChoice {
    pub code: &'static str,
    pub name: &'static str,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Info {
    pub version: &'static str,
    pub backend: String,
    pub backend_key: String,
    pub locale: &'static str,
    /// The player left the language to Windows.
    pub auto_locale: bool,
    pub locales: Vec<LocaleChoice>,
    pub bar: Option<DesignPoint>,
    /// Problems the player should know about (settings that could not be read or saved).
    pub problems: Vec<String>,
}

impl Info {
    pub fn new(settings: &Settings, locale: Locale, problems: Vec<String>) -> Self {
        Self {
            version: env!("CARGO_PKG_VERSION"),
            backend: settings.backend.clone(),
            backend_key: settings.backend_key.clone(),
            locale: locale.code(),
            auto_locale: settings.locale.is_empty(),
            locales: Locale::available().map(|(code, name)| LocaleChoice { code, name }).collect(),
            bar: settings.bar,
            problems,
        }
    }
}
