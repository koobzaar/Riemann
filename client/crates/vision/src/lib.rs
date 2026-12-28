//! Selection-panel detection on raw screen pixels. Pure: pixels in, decisions out.
//!
//! `probe` looks at a thin band (the cards' top borders) cheaply and often; `inspect` reads the
//! whole card area only when the probe passes, and returns the offered cards with their title
//! crops and signatures. `stabilize` keeps an offer's identity through title flicker, and
//! `ocr_input` prepares a title for an OCR engine.

#![forbid(unsafe_code)]

pub mod board;
mod card;
mod frame;
mod geometry;
pub mod hud;
mod ocr;
mod panel;
mod resample;
mod text;

pub use card::{Card, Followed, FrameColor, Mask, Offer, OfferKey, SAME_TITLE_DISTANCE, Title, stabilize};
pub use frame::{Frame, FrameError, Layout};
pub use geometry::{
    ARENA, ARENA_THREE, MAYHEM, MAYHEM_FOUR, MAYHEM_THREE, Profile, REFERENCE, Rect, Size, band_region, card_region,
    scaled,
};
pub use ocr::{Gray, ocr_input, score_input, small_text};
pub use panel::{Blocked, Panel, inspect, probe};
