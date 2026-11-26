//! A selection that lives in the file, and the pieces of the page it covers.
//!
//! The page is a projection of the source: every visible run carries the byte range it was drawn
//! from, and markers are not part of any run. So a selection is a range of the file — one truth,
//! the same kind the source side keeps — and what the reader sees selected is whatever part of
//! that range the page happens to be showing. Selecting `**bold**` selects the four letters, and
//! formatting then wraps a range whose ends are already inside the brackets.
//!
//! The page consumes this in the step after it: until then nothing constructs a selection, which
//! is why the module is allowed to sit here unused rather than being wired to a temporary caller.

#![allow(dead_code)]

use std::ops::Range;

use super::map;

/// A selection in the file: where it started, and where the caret is now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Selection {
    pub(crate) anchor: usize,
    pub(crate) head: usize,
}

impl Selection {
    pub(crate) fn caret(at: usize) -> Self {
        Self { anchor: at, head: at }
    }

    /// The range it covers, whichever way it was dragged.
    pub(crate) fn range(self) -> Range<usize> {
        let (start, end) = (self.anchor.min(self.head), self.anchor.max(self.head));
        start..end
    }

    pub(crate) fn is_empty(self) -> bool {
        self.anchor == self.head
    }
}

/// The characters of each run the selection covers, as indices into that run's own text.
///
/// A run's text is exactly the characters its source range holds — markers belong to no run — so
/// walking the two together turns a byte range of the file into a range of characters on screen.
pub(crate) fn visible(
    source: &str, selection: Range<usize>, runs: &[map::Run],
) -> Vec<Range<usize>> {
    let mut covered = Vec::new();
    for run in runs {
        let from = run.source.start.max(selection.start);
        let to = run.source.end.min(selection.end);
        if from >= to {
            continue;
        }
        let text = source.get(run.source.clone()).unwrap_or_default();
        let Some(start) = chars_before(text, from - run.source.start) else {
            continue;
        };
        let Some(end) = chars_before(text, to - run.source.start) else {
            continue;
        };
        if start < end {
            covered.push(start..end);
        }
    }
    covered
}

/// How many characters of `text` come before `bytes` bytes into it.
fn chars_before(text: &str, bytes: usize) -> Option<usize> {
    if bytes > text.len() || !text.is_char_boundary(bytes) {
        return None;
    }
    Some(text[..bytes].chars().count())
}

#[cfg(test)]
#[path = "select_tests.rs"]
mod tests;
