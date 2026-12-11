//! Copy-Lot: retrieves flight manual excerpts (`.pptx`) from the source directory of
//! an aircraft model into an output directory, without ever modifying the sources or
//! overwriting a file.
//!
//! - [`config`] reads `copy-lot.ini`, the list of models and their directories.
//! - [`files`] cleans the list of names, checks the directories, analyzes or copies.
//! - [`media`] lists the audio and video embedded in each presentation.
//! - `main_window` and `results_window` are the Win32 interface, compiled for
//!   Windows only so that the logic can be tested on Linux.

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
