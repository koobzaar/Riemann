//! The recommender HTTP contract (the backend's `models.py`).
//!
//! Responses keep only the fields the client reads; unknown fields are ignored so the
//! backend can grow without breaking the overlay.

mod catalog;
mod requests;
mod responses;
#[cfg(test)]
mod tests;
mod titles;

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

pub(crate) use self::responses::lenient;
pub use self::{catalog::*, requests::*, responses::*};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameMode {
    AramMayhem,
    Arena,
}

impl GameMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AramMayhem => "aram_mayhem",
            Self::Arena => "arena",
        }
    }
}

/// Display names per backend locale code (`en_us`, `pt_br`).
pub type LocalizedNames = HashMap<String, HashMap<String, String>>;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Health {
    pub snapshot_id: Option<String>,
    /// The game patch the snapshot was built from.
    #[serde(default, deserialize_with = "lenient")]
    pub catalog_patch: Option<String>,
}
