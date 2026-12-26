//! Pure domain of the Riemann client. No IO: every input arrives as a value and every
//! decision is a function of its inputs, so the rules are tested without a game running.

#![forbid(unsafe_code)]

pub mod analysis;
pub mod api;
pub mod arena;
pub mod engine;
pub mod game;
pub mod i18n;
mod roster;
pub mod rules;
pub mod source;
pub mod view;
pub mod why;

#[cfg(test)]
mod testing;
