//! The one place that names concrete sources. Adding a source is a variant here and a file;
//! removing one deletes both.

use std::{path::PathBuf, sync::Arc};

use riemann_core::source::{Backend, FrameSource, GameSource, SourceError, TitleReader};
use serde::{Deserialize, Serialize};

use crate::{backend::HttpBackend, fixture_game::FixtureGame, live_client::LiveClient};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum GameInput {
    #[default]
    Live,
    Fixture {
        path: PathBuf,
    },
}

pub fn game(input: &GameInput) -> Result<Box<dyn GameSource>, SourceError> {
    Ok(match input {
        GameInput::Live => Box::new(LiveClient::new()?),
        GameInput::Fixture { path } => Box::new(FixtureGame::new(path.clone())),
    })
}

pub fn backend(url: &str, key: &str) -> Arc<dyn Backend> {
    Arc::new(HttpBackend::new(url, key))
}

#[cfg(windows)]
pub fn frames() -> Box<dyn FrameSource> {
    Box::new(crate::screen::Screen)
}

/// The title reader for a BCP-47 tag, and the language another pack reads with when the tag's
/// Windows language pack is missing.
#[cfg(windows)]
pub fn reader(ocr_language: &str) -> Result<(Arc<dyn TitleReader>, Option<String>), SourceError> {
    let ocr = crate::windows_ocr::WindowsOcr::with_fallback(ocr_language)?;
    let fallback = ocr.fallback().then(|| ocr.language().to_owned());
    Ok((Arc::new(ocr), fallback))
}

/// The player's Windows display languages, most preferred first (BCP-47).
#[cfg(windows)]
pub fn display_languages() -> Result<Vec<String>, SourceError> {
    let languages = windows::Globalization::ApplicationLanguages::Languages()
        .map_err(|e| SourceError::Unavailable(format!("display languages: {e}")))?;
    Ok(languages.into_iter().map(|tag| tag.to_string_lossy()).collect())
}

#[cfg(all(test, windows))]
mod tests {
    #[test]
    fn the_display_languages_are_read_outside_a_package() {
        let languages = super::display_languages().expect("an unpackaged process reads them");
        assert!(!languages.is_empty());
    }
}
