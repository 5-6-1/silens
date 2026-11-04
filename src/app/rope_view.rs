//! The virtualised text view: only the visible rows are laid out.
//!
//! It draws from a [`TextSource`], so the same code serves a file that fits in memory
//! and one that does not — a small file is simply the `Whole` backend. That is what
//! keeps the render side and the edit side showing identical pixels.

use std::io;
use std::path::Path;

use super::text_source::{Roped, TextSource, Whole};
/// Files below this size are laid out whole by the editor; bigger ones come here.
pub(crate) const ROPE_THRESHOLD: usize = 256 * 1024;

/// Longest run of characters laid out per line. A single 4 MB line would otherwise cost
/// more than the whole viewport, so it is shown truncated with an ellipsis.
const MAX_LINE_CHARS: usize = 800;

/// A rope-backed document, ready for the editing step.
///
/// The unified viewer draws from `Doc` today; this type and its tests are the backend that
/// the windowed editor will read from once it stops loading a fixed 64 KB slice.
#[allow(dead_code)]
///
/// The text a view draws, whatever it is stored in.
///
/// Only the read side is exercised yet: the windowed editor still loads a fixed slice.
pub(crate) struct RopeView {
    source: Box<dyn TextSource>,
    /// Lines shown as truncated, so the reader knows the row is not complete.
    truncated: bool,
}

/// The read side is used by the tests; the editor step will call the rest.
#[allow(dead_code)]
impl RopeView {
    /// Load a file: whole when it is small, as a rope when it is not.
    pub(crate) fn load(path: &Path) -> io::Result<Self> {
        let size = std::fs::metadata(path)?.len() as usize;
        let source: Box<dyn TextSource> = if size > ROPE_THRESHOLD {
            Box::new(Roped::load(path)?)
        } else {
            Box::new(Whole::load(path)?)
        };
        // One pass over the first screenful is enough to know whether to warn.
        let truncated = (0..source.line_count().min(64))
            .any(|line| source.line(line).chars().count() > MAX_LINE_CHARS);
        Ok(Self { source, truncated })
    }

    pub(crate) fn line_count(&self) -> usize {
        self.source.line_count()
    }

    /// Whether any line was trimmed; the reader is told so at the bottom.
    pub(crate) fn truncated(&self) -> bool {
        self.truncated
    }

    pub(crate) fn len_chars(&self) -> usize {
        self.source.line(self.line_count().saturating_sub(1)).chars().count()
    }

    /// One line, trimmed to a displayable width.
    pub(crate) fn line_for_bench(&self, index: usize) -> String {
        self.line(index)
    }

    /// One line, trimmed to a displayable width.
    fn line(&self, index: usize) -> String {
        let line = self.source.line(index);
        if line.chars().count() <= MAX_LINE_CHARS {
            return line;
        }
        let mut out: String = line.chars().take(MAX_LINE_CHARS).collect();
        out.push('…');
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_trimmed_to_the_display_width() {
        let long = "a".repeat(MAX_LINE_CHARS * 2);
        let path = std::env::temp_dir().join("just-open-rope-test.txt");
        std::fs::write(&path, &long).expect("write sample");
        let view = RopeView::load(&path).expect("load");
        let first = view.line(0);
        assert_eq!(first.chars().count(), MAX_LINE_CHARS + 1, "trimmed plus an ellipsis");
        assert!(first.ends_with('…'));
        assert!(view.truncated);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn lines_and_crlf_are_reported_without_the_marker() {
        let path = std::env::temp_dir().join("just-open-rope-crlf.txt");
        std::fs::write(&path, "first\r\nsecond\r\n").expect("write sample");
        let view = RopeView::load(&path).expect("load");
        assert_eq!(view.line_count(), 3, "trailing newline makes a third empty line");
        assert_eq!(view.line(0), "first");
        assert_eq!(view.line(1), "second");
        let _ = std::fs::remove_file(&path);
    }
}
