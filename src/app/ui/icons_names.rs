//! The names of the glyphs, in the order the enum lists them.
//!
//! A caller that wants to say which icon it means (`--cmd icons`) needs one spelling per icon,
//! and the icon set is discussed by name, so the name lives beside the enum rather than in the
//! command layer — a second spelling would drift the moment a glyph is added.

use super::icons::Glyph;

impl Glyph {
    /// The word this glyph is called by: lower-case, the way it is written in a sentence.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Glyph::Undo => "undo",
            Glyph::Redo => "redo",
            Glyph::Cut => "cut",
            Glyph::Copy => "copy",
            Glyph::Paste => "paste",
            Glyph::SelectAll => "select-all",
            Glyph::Fold => "fold",
            Glyph::Unfold => "unfold",
            Glyph::Save => "save",
            Glyph::Close => "close",
            Glyph::New => "new",
            Glyph::Rename => "rename",
            Glyph::Open => "open",
            Glyph::OpenFolder => "open-folder",
            Glyph::Recent => "recent",
            Glyph::SaveAs => "save-as",
            Glyph::Quit => "quit",
            Glyph::Find => "find",
            Glyph::Goto => "goto",
            Glyph::Typography => "typography",
            Glyph::Outline => "outline",
            Glyph::History => "history",
            Glyph::Wrap => "wrap",
            Glyph::LargeFile => "large-file",
            Glyph::Theme => "theme",
            Glyph::Pin => "pin",
            Glyph::Keyboard => "keyboard",
            Glyph::Size => "size",
            Glyph::Brightness => "brightness",
            Glyph::Language => "language",
            Glyph::Settings => "settings",
            Glyph::Check => "check",
            Glyph::Refresh => "refresh",
        }
    }
}

/// Every glyph the set draws, in enum order.
pub(crate) const ALL: &[Glyph] = &[
    Glyph::Undo,
    Glyph::Redo,
    Glyph::Cut,
    Glyph::Copy,
    Glyph::Paste,
    Glyph::SelectAll,
    Glyph::Fold,
    Glyph::Unfold,
    Glyph::Save,
    Glyph::Close,
    Glyph::New,
    Glyph::Rename,
    Glyph::Open,
    Glyph::OpenFolder,
    Glyph::Recent,
    Glyph::SaveAs,
    Glyph::Quit,
    Glyph::Find,
    Glyph::Goto,
    Glyph::Typography,
    Glyph::Outline,
    Glyph::History,
    Glyph::Wrap,
    Glyph::LargeFile,
    Glyph::Theme,
    Glyph::Pin,
    Glyph::Keyboard,
    Glyph::Size,
    Glyph::Brightness,
    Glyph::Language,
    Glyph::Settings,
    Glyph::Check,
    Glyph::Refresh,
];

#[cfg(test)]
#[path = "icons_names_tests.rs"]
mod tests;
