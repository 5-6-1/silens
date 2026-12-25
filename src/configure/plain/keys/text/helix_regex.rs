//! The regular expression the selection prompts compile, and the four transforms hx applies
//! with it.
//!
//! Copied from helix 25.07.1: the transforms are `helix-core/src/selection.rs`
//! (`select_on_matches`, `split_on_matches`, `split_on_newline`, `keep_or_remove_matches`) and
//! the pattern comes from `helix-term/src/ui/mod.rs` `raw_regex_prompt`, which builds
//! `RegexBuilder::new().syntax(Config::new().case_insensitive(smart).multi_line(true))`.
//! `smart` is `config.search.smart_case && !input.chars().any(char::is_uppercase)` — one
//! uppercase letter makes the search case-sensitive.
//!
//! hx counts character indices; [`Range`] here counts bytes, so every offset is a byte offset
//! and a match is only reported where the document itself agrees it is a boundary.

use regex::Regex;

use super::doc::Doc;
use super::helix::Range;

/// Compiles `pattern` the way `raw_regex_prompt` does: multi-line, case-insensitive while the
/// pattern has no uppercase letter.
///
/// The flags are spelled inline because this drives the `regex` crate directly: `(?m)` is hx's
/// `multi_line(true)` and `(?i)` its `case_insensitive(...)`.
pub(crate) fn compile(pattern: &str) -> Result<Regex, String> {
    let smart = !pattern.chars().any(char::is_uppercase);
    let source = format!("(?m{}){pattern}", if smart { "i" } else { "" });
    Regex::new(&source).map_err(|error| error.to_string())
}

/// The text a selection covers. hx always has a one-character selection, this port can sit on an
/// empty range, so [`Range::min_width_1`] stands in for `range.from()..range.to()`.
fn covered(doc: &Doc, range: Range) -> (usize, usize, String) {
    let (from, to) = range.min_width_1(doc);
    (from, to, doc.bytes_in(from, to))
}

/// hx's `select_on_matches`: every match inside a selection becomes a selection of its own.
///
/// A zero-width match that lands exactly on the selection's end is dropped, which is what hx does
/// for `^` and `$` anchors. `None` means nothing matched, so the caller can say so.
pub(crate) fn select_on_matches(doc: &Doc, ranges: &[Range], regex: &Regex) -> Option<Vec<Range>> {
    let mut found = Vec::new();
    for range in ranges {
        let (from, to, text) = covered(doc, *range);
        for hit in regex.find_iter(&text) {
            let hit = Range::new(from + hit.start(), from + hit.end());
            if hit != Range::point(to) {
                found.push(hit);
            }
        }
    }
    (!found.is_empty()).then_some(found)
}

/// hx's `split_on_matches`: each selection is cut where the pattern matches, and the separator
/// belongs to no piece.
pub(crate) fn split_on_matches(doc: &Doc, ranges: &[Range], regex: &Regex) -> Vec<Range> {
    let mut pieces = Vec::new();
    for range in ranges {
        let (from, to, text) = covered(doc, *range);
        if from == to {
            pieces.push(*range);
            continue;
        }
        let mut start = from;
        for hit in regex.find_iter(&text) {
            pieces.push(Range::new(start, from + hit.start()));
            start = from + hit.end();
        }
        if start < to {
            pieces.push(Range::new(start, to));
        }
    }
    pieces
}

/// hx's `split_on_newline`: one selection per line, the line ending belonging to no piece.
///
/// hx asks `get_line_ending` for the width of the ending, which can be two bytes (`\r\n`). This
/// model holds LF only — a CRLF file is normalised on load and written back as CRLF — so an
/// ending here is always one byte.
pub(crate) fn split_on_newline(doc: &Doc, ranges: &[Range]) -> Vec<Range> {
    let mut pieces = Vec::new();
    for range in ranges {
        let (from, to, text) = covered(doc, *range);
        if from == to {
            pieces.push(*range);
            continue;
        }
        let bytes = text.as_bytes();
        let mut start = from;
        let mut at = 0;
        while at < bytes.len() {
            if bytes[at] != b'\n' {
                at += 1;
                continue;
            }
            let line_end = from + at + 1;
            pieces.push(Range::new(start, line_end - 1));
            start = line_end;
            at += 1;
        }
        if start < to {
            pieces.push(Range::new(start, to));
        }
    }
    pieces
}

/// hx's `keep_or_remove_matches`: keep the selections whose own text matches, or drop them when
/// `remove` is set. `None` means nothing survived.
pub(crate) fn keep_or_remove(
    doc: &Doc, ranges: &[Range], regex: &Regex, remove: bool,
) -> Option<Vec<Range>> {
    let kept: Vec<Range> = ranges
        .iter()
        .copied()
        .filter(|range| regex.is_match(&covered(doc, *range).2) != remove)
        .collect();
    (!kept.is_empty()).then_some(kept)
}

#[cfg(test)]
#[path = "helix_regex_tests.rs"]
mod tests;
