//! The Riemann overlay for League of Legends on Windows: the Tauri shell, the runtime threads
//! around `riemann_core::engine::Engine`, and the Win32 window tracking.

#![forbid(unsafe_code)]
// A release build is a GUI app: no console window next to the game.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(not(windows))]
compile_error!("Riemann's overlay runs on Windows only.");

mod files;
mod log_file;
mod runtime;
mod settings;
mod shell;
mod win;

fn main() {
    if let Err(error) = log_file::start() {
        eprintln!("nothing is logged: {error}");
    }
    if let Err(error) = shell::run() {
        log::error!("Riemann could not start: {error}");
        log::logger().flush();
        std::process::exit(1);
    }
}
