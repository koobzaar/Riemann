//! The recommender HTTP contract (the backend's `models.py`).
//!
//! Responses keep only the fields the client reads; unknown fields are ignored so the
//! backend can grow without breaking the overlay.

mod catalog;
mod requests;
mod responses;
mod titles;

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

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

#[derive(Debug, Clone, Deserialize)]
pub struct Health {
    pub snapshot_id: Option<String>,
}
