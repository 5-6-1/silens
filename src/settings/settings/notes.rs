//! Read-only prose written into `settings.conf` beside the settings it explains.
//!
//! The note is part of the same document: `##` lines are Markdown in the file and muted text
//! on the page, never an editable value.

use super::fields;

/// One note per group, in the same order as [`fields::GROUPS`].
pub(crate) const KEYS: [&str; 4] = [
    "settings-note-appearance",
    "settings-note-editor",
    "settings-note-window",
    "settings-note-keys",
];

/// The heading and prose for a group, or `None` for an unknown group.
pub(crate) fn text(group: &str) -> Option<String> {
    let index = fields::GROUPS.iter().position(|candidate| *candidate == group)?;
    Some(crate::i18n::t(KEYS[index]))
}

/// The closing Markdown guide: links to the reader's documentation and issue tracker.
pub(crate) fn guide() -> String {
    crate::i18n::t("settings-guide")
}

/// Append a group's note as a `##` block.
pub(crate) fn write(out: &mut String, index: usize) {
    out.push_str(&format!("## {}\n\n", crate::i18n::t(KEYS[index])));
}

/// Append the closing guide as one more `##` Markdown line at the very end of the file.
pub(crate) fn write_guide(out: &mut String) {
    out.push_str(&format!("\n## {}\n", guide()));
}
