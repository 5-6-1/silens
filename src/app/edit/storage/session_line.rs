//! The one line a session writes per tab, and the reader for it.
//!
//! It lives apart from the restore so the format can be tested without a window: a file written by
//! an older build has to keep parsing, and that is a property of these two functions alone.

use crate::Mode;

/// One line of the session file: path, mode, and the configuration of each side.
#[cfg(test)]
pub(crate) fn format_session_line(
    path: &std::path::Path, mode: Mode, view: &str, edit: &str,
) -> String {
    format_session_with_readonly(path, mode, view, edit, false)
}

/// The same line with the file's own `readonly` parameter recorded when it is on.
pub(crate) fn format_session_with_readonly(
    path: &std::path::Path, mode: Mode, view: &str, edit: &str, readonly: bool,
) -> String {
    let mode = match mode {
        Mode::Edit => "edit",
        Mode::View => "view",
    };
    let line = format!("{}\t{mode}\t{view}\t{edit}", path.display());
    if readonly { format!("{line}\treadonly") } else { line }
}

/// Whether the line records the file's own `readonly` parameter as on.
pub(crate) fn session_readonly(entry: &str) -> bool {
    entry.split('\t').nth(4) == Some("readonly")
}

/// The inverse of [`format_session_with_readonly`]; a missing side configuration is empty.
pub(crate) fn parse_session_line(
    entry: &str,
) -> Option<(std::path::PathBuf, Mode, String, String)> {
    let mut parts = entry.split('\t');
    let path = parts.next().filter(|part| !part.is_empty())?;
    let mode = match parts.next() {
        Some("view") => Mode::View,
        _ => Mode::Edit,
    };
    let view = parts.next().unwrap_or_default().to_owned();
    let edit = parts.next().unwrap_or_default().to_owned();
    Some((std::path::PathBuf::from(path), mode, view, edit))
}

#[cfg(test)]
mod session_line_tests {
    use super::*;

    #[test]
    fn a_session_line_round_trips() {
        let path = std::path::PathBuf::from(r"D:\spike\one-task.md");
        let line = super::format_session_line(&path, Mode::View, "Markdown", "高亮");
        let (parsed, mode, view, edit) = super::parse_session_line(&line).expect("parse");
        assert_eq!(parsed, path);
        assert_eq!(mode, Mode::View);
        assert_eq!(view, "Markdown");
        assert_eq!(edit, "高亮");
    }

    #[test]
    fn a_line_without_configurations_still_parses() {
        let line = super::format_session_line(std::path::Path::new("x.txt"), Mode::Edit, "", "");
        let (_, mode, view, edit) = super::parse_session_line(&line).expect("parse");
        assert_eq!(mode, Mode::Edit);
        assert!(view.is_empty() && edit.is_empty());
    }
}
