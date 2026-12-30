//! `ms`: hx's `surround_add` (`helix-term/src/commands.rs:6011`).
//!
//! hx waits for one more key, turns it into a pair with `match_brackets::get_pair`, inserts the
//! opening character at the range's start and the closing one at its end, and leaves the run it
//! surrounded selected — two characters wider than before, in the direction the range had. The
//! measurements are in `docs/helix-parity.md`: `ms(` on the `a` of `abc` gives `(a)bc`, and a `d`
//! straight afterwards deletes `(a)`, which is what the selection is.
use super::doc::Doc;
use super::helix::Helix;
use super::helix::Range;

/// The two characters `ch` surrounds with: a bracket pairs with its partner, everything else
/// surrounds with itself (`ms"` gives `"a"`). This is hx's `match_brackets::PAIRS`, which is
/// `BRACKETS` plus the three quote pairs.
pub(crate) fn pair(ch: char) -> (char, char) {
    match ch {
        '(' | ')' => ('(', ')'),
        '{' | '}' => ('{', '}'),
        '[' | ']' => ('[', ']'),
        '<' | '>' => ('<', '>'),
        '‘' | '’' => ('‘', '’'),
        '“' | '”' => ('“', '”'),
        '«' | '»' => ('«', '»'),
        '「' | '」' => ('「', '」'),
        '（' | '）' => ('（', '）'),
        other => (other, other),
    }
}

/// Delete the pair around the range and leave the cursor where its opening character was: hx's
/// `md`. `ch` names the pair to look for, `None` takes the closest one (`md m`).
pub(crate) fn delete(doc: &mut Doc, range: Range, ch: Option<char>) -> Option<Range> {
    let (open, close) = find(doc, range, ch)?;
    // The closing character goes first: writing after the opening one cannot move it.
    let close_end = doc.next_char(close);
    let _ = doc.commit_current(&[crate::text_edit::TextEdit::new(close, close_end, "")]);
    let open_end = doc.next_char(open);
    let _ = doc.commit_current(&[crate::text_edit::TextEdit::new(open, open_end, "")]);
    Some(Range::point(open))
}

/// The positions of the pair named by `ch` (`None` for the closest one) around the range.
pub(crate) fn found(doc: &Doc, range: Range, ch: Option<char>) -> Option<(usize, usize)> {
    find(doc, range, ch)
}

/// Swap a known pair for a pair of `to`: the second half of hx's `mr`, which asks for the pair first
/// and the replacement second.
pub(crate) fn swap(doc: &mut Doc, open: usize, close: usize, to: char) -> Range {
    let (new_open, new_close) = pair(to);
    let close_end = doc.next_char(close);
    let _ = doc.commit_current(&[crate::text_edit::TextEdit::new(
        close,
        close_end,
        new_close.to_string(),
    )]);
    let open_end = doc.next_char(open);
    let _ = doc.commit_current(&[crate::text_edit::TextEdit::new(
        open,
        open_end,
        new_open.to_string(),
    )]);
    Range::point(open)
}

fn find(doc: &Doc, range: Range, ch: Option<char>) -> Option<(usize, usize)> {
    match ch {
        None => super::helix_pairs::closest(doc, range),
        Some(ch) => super::helix_pairs::named(doc, range, ch),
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
    let _ = doc.commit_current(&[crate::text_edit::TextEdit::new(
        to,
        to,
        close.encode_utf8(&mut buffer),
    )]);
    let mut buffer = [0u8; 4];
    let _ = doc.commit_current(&[crate::text_edit::TextEdit::new(
        from,
        from,
        open.encode_utf8(&mut buffer),
    )]);
    if range.head < range.anchor {
        Range::new(to + widen, from)
    } else {
        Range::new(from, to + widen)
    }
}

/// `ms`: wrap every selection, from the bottom of the document up.
///
/// An insertion below a selection moves it, and one above does not — the same arithmetic
/// `helix_multi` does for written text, kept here because the pair is two writes, not one step.
pub(crate) fn add_to_each(doc: &mut Doc, helix: &mut Helix, ch: char) {
    let mut all: Vec<Range> = helix.others.clone();
    all.push(helix.range);
    all.sort_by_key(|range| range.from());
    if all.len() < 2 {
        helix.range = add(doc, helix.range, ch);
        super::helix_apply::sync(doc, helix.range);
        return;
    }
    let mut raw: Vec<(i64, i64, i64)> = Vec::with_capacity(all.len());
    for range in all.iter().rev() {
        let moved = add(doc, *range, ch);
        let delta =
            (moved.to() as i64 - moved.from() as i64) - (range.to() as i64 - range.from() as i64);
        raw.push((moved.from() as i64, moved.to() as i64, delta));
    }
    raw.reverse();
    let mut shift = 0i64;
    let mut placed: Vec<Range> = Vec::with_capacity(raw.len());
    for (from, to, delta) in &raw {
        let from = (*from + shift).max(0) as usize;
        let to = (*to + shift).max(from as i64) as usize;
        placed.push(Range::new(from, to));
        shift += delta;
    }
    helix.range = placed[0];
    helix.others = placed[1..].to_vec();
    super::helix_apply::sync(doc, helix.range);
}

#[cfg(test)]
#[path = "helix_surround_tests.rs"]
mod tests;
