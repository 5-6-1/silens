//! Where a motion lands: the arithmetic of `w`, `b`, `e`, `f` and the line helpers they share.
//!
//! Split out of `helix_apply` so that the step machine and the motion arithmetic each stay
//! readable, and so the line helpers can be tested through the same door the steps use.

use super::doc::Doc;
use super::helix::Motion;
pub(crate) fn target(doc: &Doc, head: usize, motion: Motion, count: usize, _extend: bool) -> usize {
    match motion {
        Motion::Left => (0..count).fold(head, |at, _| doc.prev_char(at)),
        Motion::Right => {
            (0..count).fold(head, |at, _| doc.next_char(at).max(at + 1)).min(doc.len())
        }
        Motion::Up => {
            let (row, column) = doc.line_col(head);
            let row = row.saturating_sub(count);
            doc.index_of(row, column)
        }
        Motion::Down => {
            let (row, column) = doc.line_col(head);
            let row = (row + count).min(doc.line_count().saturating_sub(1));
            doc.index_of(row, column)
        }
        Motion::WordForward => words(doc, head, count, Direction::Forward, false),
        Motion::WordBack => words(doc, head, count, Direction::Back, false),
        Motion::WordEnd => words(doc, head, count, Direction::End, false),
        Motion::WordForwardBig => words(doc, head, count, Direction::Forward, true),
        Motion::WordBackBig => words(doc, head, count, Direction::Back, true),
        Motion::WordEndBig => words(doc, head, count, Direction::End, true),
        Motion::LineStart => {
            let (row, _) = doc.line_col(head);
            doc.index_of(row, 0)
        }
        Motion::LineEnd => {
            let (row, _) = doc.line_col(head);
            line_end(doc, row)
        }
        Motion::FirstNonBlank => {
            let (row, _) = doc.line_col(head);
            first_non_blank(doc, row).unwrap_or_else(|| doc.index_of(row, 0))
        }
        Motion::FileStart => 0,
        Motion::FileEnd => doc.offset_of_last_row(),
        Motion::GotoLine(line) => {
            let row = line.saturating_sub(1).min(doc.line_count().saturating_sub(1));
            doc.index_of(row, 0)
        }
        Motion::Find { target, forward, till } => find(doc, head, target, forward, till, count),
    }
}

/// The byte just before the newline that ends `row`.
pub(crate) fn line_end(doc: &Doc, row: usize) -> usize {
    let last = doc.line_count().saturating_sub(1);
    if row >= last {
        return doc.len();
    }
    doc.index_of(row + 1, 0).saturating_sub(1)
}

/// Where the row's own line ends, newline included.
pub(crate) fn line_break_end(doc: &Doc, row: usize) -> usize {
    let last = doc.line_count().saturating_sub(1);
    if row >= last { doc.len() } else { doc.index_of(row + 1, 0) }
}

/// First character of the row that is not a space or a tab.
pub(crate) fn first_non_blank(doc: &Doc, row: usize) -> Option<usize> {
    let start = doc.index_of(row, 0);
    let end = line_end(doc, row);
    let text = doc.slice(start, end);
    text.char_indices()
        .find(|(_, ch)| !matches!(ch, ' ' | '\t'))
        .map(|(offset, _)| start + offset)
        .or(Some(start))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CharClass {
    Word,
    Punctuation,
    Space,
}

fn class_of(ch: char) -> CharClass {
    if ch.is_alphanumeric() || ch == '_' {
        CharClass::Word
    } else if ch.is_whitespace() {
        CharClass::Space
    } else {
        CharClass::Punctuation
    }
}

fn class_at(doc: &Doc, at: usize) -> Option<CharClass> {
    doc.slice(at, doc.next_char(at)).chars().next().map(class_of)
}

#[derive(Clone, Copy)]
enum Direction {
    Forward,
    Back,
    End,
}

/// `w`, `b` and `e`: stop at the same places Helix does — the start of the next word for `w`,
/// the start of the previous one for `b`, the last character of the word for `e`.
///
/// `big` is Helix's `W`, `B` and `E`: a WORD runs until whitespace, so `one-of-a-kind` is one
/// stop instead of seven.
fn same_run(a: Option<CharClass>, b: Option<CharClass>, big: bool) -> bool {
    match (a, b) {
        (Some(a), Some(b)) if big => (a == CharClass::Space) == (b == CharClass::Space),
        (a, b) => a == b,
    }
}

fn words(doc: &Doc, from: usize, count: usize, direction: Direction, big: bool) -> usize {
    let mut at = from;
    for _ in 0..count {
        match direction {
            Direction::Forward => {
                let start = class_at(doc, at);
                if let Some(class) = start {
                    while at < doc.len() && same_run(class_at(doc, at), Some(class), big) {
                        at = doc.next_char(at);
                    }
                }
                while at < doc.len() && class_at(doc, at) == Some(CharClass::Space) {
                    at = doc.next_char(at);
                }
            }
            Direction::Back => {
                while at > 0 && class_at(doc, doc.prev_char(at)) == Some(CharClass::Space) {
                    at = doc.prev_char(at);
                }
                if at > 0 {
                    let class = class_at(doc, doc.prev_char(at));
                    while at > 0 && same_run(class_at(doc, doc.prev_char(at)), class, big) {
                        at = doc.prev_char(at);
                    }
                }
            }
            Direction::End => {
                // `e` lands on the last character of the word: skip the gap first, then walk the
                // word to its end. The head is exclusive, so the cursor sits just past that char.
                while at < doc.len() && class_at(doc, at) == Some(CharClass::Space) {
                    at = doc.next_char(at);
                }
                let class = class_at(doc, at);
                while at < doc.len() && same_run(class_at(doc, at), class, big) {
                    at = doc.next_char(at);
                }
            }
        }
    }
    at
}

/// `f`, `t` and their backwards twins. Helix searches the rest of the line only, which is also
/// what makes `f` cheap on a huge file.
fn find(doc: &Doc, from: usize, target: char, forward: bool, till: bool, count: usize) -> usize {
    let (row, _) = doc.line_col(from);
    let start = doc.index_of(row, 0);
    let end = line_end(doc, row);
    let mut at = from;
    for _ in 0..count {
        if forward {
            let mut next = at;
            loop {
                if next >= end {
                    return at;
                }
                next = doc.next_char(next);
                if doc.slice(next, doc.next_char(next)).starts_with(target) {
                    at = next;
                    break;
                }
            }
        } else {
            let mut next = at;
            loop {
                if next <= start {
                    return at;
                }
                next = doc.prev_char(next);
                if doc.slice(next, doc.next_char(next)).starts_with(target) {
                    at = next;
                    break;
                }
            }
        }
    }
    if till { if forward { doc.prev_char(at).max(from) } else { doc.next_char(at) } } else { at }
}
