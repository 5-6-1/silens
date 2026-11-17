//! `ms`: hx's `surround_add` (`helix-term/src/commands.rs:6011`).
//!
//! hx waits for one more key, turns it into a pair with `match_brackets::get_pair`, inserts the
//! opening character at the range's start and the closing one at its end, and leaves the run it
//! surrounded selected — two characters wider than before, in the direction the range had. The
//! measurements are in `docs/helix-parity.md`: `ms(` on the `a` of `abc` gives `(a)bc`, and a `d`
//! straight afterwards deletes `(a)`, which is what the selection is.
use super::doc::Doc;
use super::helix::Range;

/// The two characters `ch` surrounds with: a bracket pairs with its partner, everything else
/// surrounds with itself (`ms"` gives `"a"`), which is hx's `match_brackets::get_pair`.
pub(crate) fn pair(ch: char) -> (char, char) {
    match ch {
        '(' | ')' => ('(', ')'),
        '[' | ']' => ('[', ']'),
        '{' | '}' => ('{', '}'),
        '<' | '>' => ('<', '>'),
        other => (other, other),
    }
}

/// Surround the range and select the surrounded run, keeping the direction it had.
pub(crate) fn add(doc: &mut Doc, range: Range, ch: char) -> Range {
    let (open, close) = pair(ch);
    // A cursor that has not moved yet is an empty range, and hx's normal-mode selection always
    // covers a character, so the pair goes around the one under it.
    let (from, to) = range.min_width_1(doc);
    let widen = open.len_utf8() + close.len_utf8();
    // The closing character goes in first: writing it at `to` cannot move `from`.
    let mut buffer = [0u8; 4];
    doc.replace_range(to, to, close.encode_utf8(&mut buffer));
    let mut buffer = [0u8; 4];
    doc.replace_range(from, from, open.encode_utf8(&mut buffer));
    if range.head < range.anchor {
        Range::new(to + widen, from)
    } else {
        Range::new(from, to + widen)
    }
}

#[cfg(test)]
#[path = "helix_surround_tests.rs"]
mod tests;
