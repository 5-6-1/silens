//! A selection that lives in the file, and the pieces of the page it covers.
//!
//! The page is a projection of the source: every visible run carries the byte range it was drawn
//! from, and markers are not part of any run. So a selection is a range of the file — one truth,
//! the same kind the source side keeps — and what the reader sees selected is whatever part of
//! that range the page happens to be showing. Selecting `**bold**` selects the four letters, and
//! formatting then wraps a range whose ends are already inside the brackets.
//!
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

    /// The same selection with its far end moved, which is what Shift and dragging do.
    pub(crate) fn stretched_to(self, at: usize) -> Self {
        Self { anchor: self.anchor, head: at }
    }

    /// A selection given both of its ends, which is what a double or triple click makes.
    pub(crate) fn span(start: usize, end: usize) -> Self {
        Self { anchor: start, head: end }
    }

    /// The range it covers, whichever way it was dragged.
    pub(crate) fn range(self) -> Range<usize> {
        let (start, end) = (self.anchor.min(self.head), self.anchor.max(self.head));
        start..end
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

/// Where the `index`-th visible character of a run sits in the file.
///
/// The run's source range holds exactly its characters — no markers — so walking both sides
/// together lands on the byte the projection was drawn from.
pub(crate) fn byte_of_char(source: &str, run: &map::Run, index: usize) -> Option<usize> {
    let text = source.get(run.source.clone())?;
    let mut seen = 0;
    for (offset, _) in text.char_indices() {
        if seen == index {
            return Some(run.source.start + offset);
        }
        seen += 1;
    }
    (seen == index).then_some(run.source.end)
}

#[cfg(test)]
#[path = "select_tests.rs"]
mod tests;
