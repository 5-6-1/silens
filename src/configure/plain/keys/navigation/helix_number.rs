//! `Ctrl-a` / `Ctrl-x`: hx's `increment` / `decrement`
//! (`helix-term/src/keymap/default.rs:337-338`).
//!
//! Measured on hx 25.07.1 with the same technique as the word motions: the key changes the one
//! digit the cursor sits on, not the number that digit belongs to, and it replaces the character
//! with the decimal result — so `9` + 1 becomes `10` and `0` - 1 becomes `-1`. The cursor lands on
//! the last character of what was written, which is why hx reports column 4 for a digit that began
//! in column 3. A cursor anywhere else, including on the `-` of a negative number, is left alone,
//! and a count multiplies the step (`7` then `Ctrl-x` on `5` gives `-2`).
use super::doc::Doc;
use super::helix::{Helix, Range};

/// `Ctrl-a` and `Ctrl-x`: bump the digit the cursor sits on. A count typed in front multiplies the
/// step, the way hx's `7` then `Ctrl-x` on `5` leaves `-2`.
pub(crate) fn keys(doc: &mut Doc, state: &mut Helix, delta: i64) -> bool {
    let count = state.count.take().unwrap_or(1);
    let Some(moved) = bump(doc, state.range, delta, count) else {
        return false;
    };
    state.range = moved;
    super::helix_apply::sync(doc, moved);
    true
}

/// Move the digit under the cursor by `delta * count`, returning where the cursor lands.
///
/// `delta` is `1` for `Ctrl-a` and `-1` for `Ctrl-x`.
pub(crate) fn bump(doc: &mut Doc, range: Range, delta: i64, count: usize) -> Option<Range> {
    let at = range.cursor(doc);
    if at >= doc.len() {
        return None;
    }
    let ch = super::helix_word::char_at(doc, at);
    if !ch.is_ascii_digit() {
        return None;
    }
    let value = i64::from(ch as u8 - b'0') + delta * count as i64;
    let text = value.to_string();
    let _ = doc.commit_current(&[crate::text_edit::TextEdit::new(at, at + 1, &text)]);
    Some(Range::point(at + text.len() - 1))
}

#[cfg(test)]
#[path = "helix_number_tests.rs"]
mod tests;
