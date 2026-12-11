// No console window behind the graphical interface.
#![cfg_attr(windows, windows_subsystem = "windows")]
// Outside Windows, only the tests use the logic: no needless warnings.
#![cfg_attr(not(windows), allow(dead_code))]

mod config;
mod files;
mod media;
#[cfg(windows)]
mod main_window;
#[cfg(windows)]
mod results_window;

#[cfg(windows)]
fn main() {
    main_window::run();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Copy-Lot only runs on Windows.");
}
