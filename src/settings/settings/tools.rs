//! The quick tools in the middle of the menu bar: which names the file may carry.
//!
//! Split out of `src/settings/settings.rs`, which sits on its line budget. The names are plain
//! strings on purpose: a tool added later does not need a migration, and a name this build does
//! not know is kept in the file and simply not drawn (`app::toolbar::Tool::parse` refuses it).

/// What the bar holds before the reader changes it: the four things a writing session does most,
/// and nothing else — a row of icons is a promise that each one is worth its width.
pub(crate) fn default_tools() -> Vec<String> {
    ["save", "undo", "redo", "find"].map(str::to_owned).to_vec()
}

/// Split a `tools` line into names, keeping the reader's order and dropping blanks.
pub(crate) fn tool_names(value: &str) -> Vec<String> {
    value.split(',').map(str::trim).filter(|name| !name.is_empty()).map(str::to_lowercase).collect()
}
