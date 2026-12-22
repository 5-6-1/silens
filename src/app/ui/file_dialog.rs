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
    pick_file_with_filter(None)
}

/// Pick one file, optionally narrowing the dialog by a `名称 (*.ext;*.ext2)` hint.
pub(crate) fn pick_file_with_filter(filter: Option<&str>) -> Option<PathBuf> {
    let _native = Native::open();
    let mut dialog = rfd::FileDialog::new();
    if let Some((name, extensions)) = filter.and_then(dialog_filter) {
        dialog = dialog.add_filter(name, &extensions);
    }
    dialog.pick_file()
}

/// Read the display name and extensions from a `.filter` hint; unknown shapes simply mean "all".
fn dialog_filter(text: &str) -> Option<(String, Vec<String>)> {
    let open = text.find('(')?;
    let close = text.rfind(')')?;
    if close <= open + 1 {
        return None;
    }
    let name = text[..open].trim();
    let name = if name.is_empty() { "Files" } else { name };
    let extensions: Vec<String> = text[open + 1..close]
        .split([';', ',', ' '])
        .filter_map(|part| part.trim().strip_prefix("*.").or_else(|| part.trim().strip_prefix('.')))
        .filter(|ext| !ext.is_empty() && ext.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
        .map(str::to_owned)
        .collect();
    (!extensions.is_empty()).then(|| (name.to_owned(), extensions))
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

#[cfg(test)]
mod dialog_filter_tests {
    use super::dialog_filter;

    #[test]
    fn a_filter_hint_names_its_file_types() {
        assert_eq!(
            dialog_filter("Fonts (*.ttf;*.otf)"),
            Some(("Fonts".to_owned(), vec!["ttf".to_owned(), "otf".to_owned()]))
        );
        assert_eq!(
            dialog_filter("图片(.png, .JPG)"),
            Some(("图片".to_owned(), vec!["png".to_owned(), "JPG".to_owned()]))
        );
    }

    #[test]
    fn an_unreadable_filter_hint_shows_every_file() {
        assert_eq!(dialog_filter("Fonts"), None);
        assert_eq!(dialog_filter("Fonts (*)"), None);
        assert_eq!(dialog_filter("Fonts (..)"), None);
    }
}
