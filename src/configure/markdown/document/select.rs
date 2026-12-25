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
    let whole = source.get(run.source.clone())?;
    // A link's run carries its whole construct but only its text is drawn, so the characters the
    // reader sees start past the opening bracket and stop before the closing one.
    let (skip, text) = match (run.url.is_some(), whole.strip_prefix('[')) {
        (true, Some(rest)) => match rest.split_once("](") {
            Some((body, _)) => (1, body),
            None => (0, whole),
        },
        _ => (0, whole),
    };
    let mut seen = 0;
    for (offset, _) in text.char_indices() {
        if seen == index {
            return Some(run.source.start + skip + offset);
        }
        seen += 1;
    }
    (seen == index).then_some(run.source.start + skip + text.len())
}

#[cfg(test)]
#[path = "select_tests.rs"]
mod tests;
