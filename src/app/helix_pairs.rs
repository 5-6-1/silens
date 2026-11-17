//! Bracket pairs: hx's `helix-core/src/surround.rs` and `helix-core/src/match_brackets.rs`.
//!
//! hx counts character indices; a [`Range`] here counts bytes, so every step is
//! [`Doc::prev_char`] / [`Doc::next_char`]. The tables are hx's own: `BRACKETS` are the pairs that
//! can be matched in plain text, and quotes pair with themselves (`ms"` gives `"a"`).
//!
//! Measurements behind the port are in `docs/helix-parity.md`: on `(abc) def`, `llmmd` deletes the
//! `b` (a cursor inside a pair does not match — hx's `find_matching_bracket_plaintext` looks only at
//! the character under the cursor), `mmd` on the `(` deletes the `)`, and `llmdm` drops both
//! brackets.
use super::doc::Doc;
use super::helix::Range;
use super::helix_surround::pair;
use super::helix_word::char_at;

/// hx's `MAX_PLAINTEXT_SCAN`: a match further away than this is not looked for.
const MAX_SCAN: usize = 10_000;

pub(crate) fn is_open_bracket(ch: char) -> bool {
    matches!(ch, '(' | '{' | '[' | '<' | '‘' | '“' | '«' | '「' | '（')
}

pub(crate) fn is_close_bracket(ch: char) -> bool {
    matches!(ch, ')' | '}' | ']' | '>' | '’' | '”' | '»' | '」' | '）')
}

/// Is the character under the cursor one hx can match in plain text?
pub(crate) fn is_bracket(ch: char) -> bool {
    is_open_bracket(ch) || is_close_bracket(ch)
}

/// The position of the bracket that closes (or opens) the one under the cursor: hx's
/// `find_matching_bracket_plaintext`. `None` when the cursor is not on a bracket or the partner is
/// missing.
pub(crate) fn matching(doc: &Doc, at: usize) -> Option<usize> {
    let bracket = char_at(doc, at);
    if !is_bracket(bracket) {
        return None;
    }
    let (open, close) = pair(bracket);
    let partner = if open == bracket { close } else { open };
    let forward = is_open_bracket(bracket);
    let mut depth = 1usize;
    let mut at = at;
    for _ in 0..MAX_SCAN {
        at = if forward { doc.next_char(at) } else { doc.prev_char(at) };
        if at >= doc.len() && forward {
            return None;
        }
        let candidate = char_at(doc, at);
        if candidate == bracket {
            depth += 1;
        } else if candidate == partner {
            if depth == 1 {
                return Some(at);
            }
            depth -= 1;
        }
    }
    None
}

/// The n-th unclosed `open` before `at`, stepping over nested pairs: hx's `find_nth_open_pair`.
pub(crate) fn open_pair(doc: &Doc, open: char, close: char, at: usize, n: usize) -> Option<usize> {
    if char_at(doc, at) == open {
        return Some(at);
    }
    let mut pos = at;
    for _ in 0..n {
        let mut step_over = 0usize;
        loop {
            if pos == 0 {
                return None;
            }
            pos = doc.prev_char(pos);
            let ch = char_at(doc, pos);
            if ch == close {
                step_over += 1;
            } else if ch == open {
                if step_over == 0 {
                    break;
                }
                step_over -= 1;
            }
        }
    }
    Some(pos)
}

/// The n-th unclosed `close` after `at`: hx's `find_nth_close_pair`.
pub(crate) fn close_pair(doc: &Doc, open: char, close: char, at: usize, n: usize) -> Option<usize> {
    if char_at(doc, at) == close {
        return Some(at);
    }
    let mut pos = at;
    for _ in 0..n {
        let mut step_over = 0usize;
        loop {
            if pos >= doc.len() {
                return None;
            }
            pos = doc.next_char(pos);
            let ch = char_at(doc, pos);
            if ch == open {
                step_over += 1;
            } else if ch == close {
                if step_over == 0 {
                    break;
                }
                step_over -= 1;
            }
        }
    }
    Some(pos)
}

/// The pair that encloses the range: hx's `find_nth_closest_pairs_pos`, plain-text path. The pair
/// has to enclose the whole selection, not only the cursor.
pub(crate) fn closest(doc: &Doc, range: Range) -> Option<(usize, usize)> {
    let pos = range.from();
    let mut stack: Vec<char> = Vec::new();
    let mut at = pos;
    while at < doc.len() {
        let ch = char_at(doc, at);
        if is_open_bracket(ch) {
            stack.push(ch);
        } else if is_close_bracket(ch) {
            let (open, close) = pair(ch);
            if stack.last() == Some(&open) {
                stack.pop();
            } else if let Some(open_pos) = open_pair(doc, open, close, at, 1)
                && open_pos <= pos.saturating_add(1)
                && at >= range.to().saturating_sub(1)
            {
                return Some((open_pos, at));
            }
        }
        at = doc.next_char(at);
    }
    None
}

/// The pair of `ch` around the range, where `ch` names the character to look for (a bracket, or a
/// quote for the pairs that pair with themselves): hx's `find_nth_pairs_pos`.
pub(crate) fn named(doc: &Doc, range: Range, ch: char) -> Option<(usize, usize)> {
    if doc.len() < 2 || range.to() >= doc.len() {
        return None;
    }
    let (open, close) = pair(ch);
    let pos = range.cursor(doc);
    if open == close {
        if char_at(doc, pos) == open {
            return None;
        }
        let before = find_prev(doc, open, pos)?;
        let after = find_next(doc, close, pos)?;
        return Some((before, after));
    }
    let before = open_pair(doc, open, close, pos, 1)?;
    let after = close_pair(doc, open, close, pos, 1)?;
    Some((before, after))
}

fn find_prev(doc: &Doc, needle: char, at: usize) -> Option<usize> {
    let mut at = at;
    while at > 0 {
        at = doc.prev_char(at);
        if char_at(doc, at) == needle {
            return Some(at);
        }
    }
    None
}

fn find_next(doc: &Doc, needle: char, at: usize) -> Option<usize> {
    let mut at = at;
    while at < doc.len() {
        at = doc.next_char(at);
        if char_at(doc, at) == needle {
            return Some(at);
        }
    }
    None
}

#[cfg(test)]
#[path = "helix_pairs_tests.rs"]
mod tests;
