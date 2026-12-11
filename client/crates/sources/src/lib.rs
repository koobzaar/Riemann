//! Pluggable inputs of the Riemann client: implementations of `riemann_core::source`, chosen
//! by `registry`.

#![forbid(unsafe_code)]

mod backend;
mod fixture_game;
mod http;
mod live_client;
pub mod registry;
pub mod riot_settings;
#[cfg(windows)]
mod screen;
#[cfg(windows)]
pub mod windows_ocr;

pub use registry::GameInput;
