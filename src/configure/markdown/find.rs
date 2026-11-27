//! Finding on the page: which bytes a query covers, and where those bytes were drawn.
//!
//! The page is a projection, so a match is a byte range of the file and its band is the rectangle
//! of every run that range falls in. Nothing here paints: it answers "where is it" so the page can
//! both mark it and scroll to it.

use std::ops::Range;

use super::flow::Drawn;

/// Every place `query` appears in `source`, in file bytes.
///
/// An ASCII query matches without regard to case, the way the find bar does; anything else is
/// compared as typed, because folding case changes byte lengths in most scripts and the offsets
/// have to stay offsets of the file.
pub(crate) fn hits(source: &str, query: &str) -> Vec<Range<usize>> {
    if query.is_empty() || query.len() > source.len() {
        return Vec::new();
    }
    let (haystack, needle) = if source.is_ascii() && query.is_ascii() {
        (source.to_ascii_lowercase(), query.to_ascii_lowercase())
    } else {
        (source.to_owned(), query.to_owned())
    };
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(at) = haystack[from..].find(&needle) {
        let start = from + at;
        found.push(start..start + needle.len());
        from = start + needle.len();
    }
    found
}

/// The band a match covers: the rectangles of the runs its bytes were drawn in, joined.
///
/// A match can run over several runs (an emphasis in the middle of a word, a link inside a
/// sentence), and a match of a whole line covers them all.
pub(crate) fn band(drawn: &[Drawn], hit: &Range<usize>) -> Option<egui::Rect> {
    drawn
        .iter()
        .filter(|run| overlaps(&run.run.source, hit))
        .map(|run| run.rect)
        .reduce(|left, right| left.union(right))
}

fn overlaps(run: &Range<usize>, hit: &Range<usize>) -> bool {
    run.start < hit.end && hit.start < run.end
}

#[cfg(test)]
#[path = "find_tests.rs"]
mod tests;
