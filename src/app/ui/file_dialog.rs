//! The three native pickers, each with the "a person is being asked" flag bound around it.
//!
//! `rfd` blocks the frame loop for as long as its dialog is up, which is right — a modal dialog
//! that lets the app behind it run is not modal. The flag is what lets the control channel refuse
//! a `--cmd` immediately instead of waiting out its deadline (`dialog.rs` explains the trade).
//! Keeping all three calls here is what makes that flag impossible to forget at a new call site.

use std::path::PathBuf;

use super::dialog::Native;

/// Pick one file to open. `None` when the reader cancelled.
pub(crate) fn pick_file() -> Option<PathBuf> {
    let _native = Native::open();
    rfd::FileDialog::new().pick_file()
}

/// Pick a folder to open. `None` when the reader cancelled.
pub(crate) fn pick_folder() -> Option<PathBuf> {
    let _native = Native::open();
    rfd::FileDialog::new().pick_folder()
}

/// Ask where to write `name`. `None` when the reader cancelled.
pub(crate) fn save_as(name: String) -> Option<PathBuf> {
    let _native = Native::open();
    rfd::FileDialog::new().set_file_name(name).save_file()
}
