//! Turning a Helix intent into a change: selections first, text second.
//!
//! Every step that is not Insert begins by working out what is selected — the anchor the
//! translator kept, and the caret the document has — because that pair *is* what `d`, `c`, `y`
//! and `p` act on. In normal mode a bare cursor means "the character under it", which is why `d`
//! on its own deletes one character without any argument.

use super::doc::Doc;
use super::helix::{Helix, InsertKind, Mode, Motion, Step};

/// What happened, so the frame can mark the tab dirty, move the clipboard and the mode chip.
#[derive(Default)]
pub(crate) struct Done {
    pub(crate) changed: bool,
    pub(crate) yanked: Option<String>,
    /// Set when the step put the document into Insert mode.
    pub(crate) insert: bool,
}

/// Run one step. The translator is passed in because a selection has two ends and only the
/// translator knows which end the reader is extending from.
pub(crate) fn apply(doc: &mut Doc, step: Step, helix: &mut Helix, clipboard: Option<&str>) -> Done {
    let mut done = Done::default();
    match step {
        Step::Move { motion, count, extend } => {
            let head = doc.caret();
            let anchor = if extend { helix.anchor() } else { head };
            let target = target(doc, head, motion, count, extend);
            select(doc, anchor, target);
            helix.set_anchor(anchor);
        }
        Step::Line => {
            let (row, _) = doc.line_col(doc.caret());
            let start = doc.index_of(row, 0);
            // `x` takes the line *and* its newline: `xd` on the first of three lines leaves two.
            let end = line_break_end(doc, row);
            select(doc, start, end);
            helix.set_anchor(start);
        }
        Step::Select => {
            // Helix's normal-mode cursor is one character, so `v` starts from that character and
            // each following motion extends by one.
            let at = doc.caret().min(doc.len());
            let head = doc.next_char(at).max(at + 1).min(doc.len());
            helix.set_anchor(at);
            select(doc, at, head);
        }
        Step::Unselect => {
            let caret = doc.caret();
            collapse(doc, caret);
            helix.set_anchor(caret);
        }
        Step::SelectAll => {
            doc.select_all();
            helix.set_anchor(0);
        }
        Step::Delete | Step::Change => {
            let (from, to) = selection_or_char(doc);
            if from < to {
                done.yanked = Some(doc.slice(from, to));
                doc.replace_range(from, to, "");
                done.changed = true;
            }
            collapse(doc, from);
            helix.set_anchor(from);
            if let Step::Change = step {
                helix.set_mode(Mode::Insert);
                done.insert = true;
            }
        }
        Step::Yank => {
            // Helix keeps the selection after a yank, which is what lets yp paste the thing
            // just copied instead of a single character.
            let (from, to) = selection_or_char(doc);
            done.yanked = Some(doc.slice(from, to));
            helix.set_anchor(from);
        }
        Step::Paste { before } => {
            let text = clipboard.unwrap_or_default();
            if !text.is_empty() {
                let (from, to) = selection_or_char(doc);
                let at = if before { from } else { to };
                doc.replace_range(at, at, text);
                done.changed = true;
                collapse(doc, at + text.len());
                helix.set_anchor(at + text.len());
            }
        }
        Step::Insert(kind) => {
            let (from, to) = selection_or_char(doc);
            let at = match kind {
                InsertKind::Before => from,
                InsertKind::After => to,
                InsertKind::LineStart => {
                    let (row, _) = doc.line_col(from);
                    let start = doc.index_of(row, 0);
                    // Helix's `I` inserts before the first non-blank character, not before the
                    // indentation — that is what makes it useful in code.
                    first_non_blank(doc, row).unwrap_or(start)
                }
                InsertKind::LineEnd => {
                    let (row, _) = doc.line_col(from);
                    line_end(doc, row)
                }
                InsertKind::LineBelow => {
                    let (row, _) = doc.line_col(from);
                    let end = line_end(doc, row);
                    doc.replace_range(end, end, "\n");
                    done.changed = true;
                    end + 1
                }
                InsertKind::LineAbove => {
                    let (row, _) = doc.line_col(from);
                    let start = doc.index_of(row, 0);
                    doc.replace_range(start, start, "\n");
                    done.changed = true;
                    start
                }
            };
            collapse(doc, at);
            helix.set_anchor(at);
            helix.set_mode(Mode::Insert);
            done.insert = true;
        }
        Step::Leave => {
            let caret = doc.caret();
            collapse(doc, caret);
            helix.set_anchor(caret);
            helix.set_mode(Mode::Normal);
        }
        Step::Undo => {
            done.changed = doc.undo();
            if done.changed {
                collapse(doc, doc.caret());
            }
        }
        Step::Redo => {
            done.changed = doc.redo();
            if done.changed {
                collapse(doc, doc.caret());
            }
        }
    }
    done
}

/// Put the selection between `anchor` and `target`, caret on the later end.
///
/// The document's own selection is half-open, so a selection of one character is
/// `[min, min + 1)` — Helix's normal-mode cursor is exactly that, and every `d` relies on it.
fn select(doc: &mut Doc, anchor: usize, target: usize) {
    let (from, to) = (anchor.min(target), anchor.max(target));
    let to = to.max(from + 1).min(doc.len());
    doc.move_caret(from, false);
    doc.move_caret(to, true);
}

/// Leave the caret at `at` with nothing selected.
fn collapse(doc: &mut Doc, at: usize) {
    let at = at.min(doc.len());
    doc.move_caret(at, false);
}

/// The selection `d`/`c`/`y` act on: what is selected, or the character under the caret.
fn selection_or_char(doc: &Doc) -> (usize, usize) {
    if let Some((from, to)) = doc.selection()
        && from < to
    {
        return (from, to);
    }
    let from = doc.caret().min(doc.len());
    let to = doc.next_char(from).max(from + 1).min(doc.len().max(from + 1));
    (from, to)
}

fn target(doc: &Doc, head: usize, motion: Motion, count: usize, _extend: bool) -> usize {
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
        Motion::WordForward => words(doc, head, count, Direction::Forward),
        Motion::WordBack => words(doc, head, count, Direction::Back),
        Motion::WordEnd => words(doc, head, count, Direction::End),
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
fn line_end(doc: &Doc, row: usize) -> usize {
    let last = doc.line_count().saturating_sub(1);
    if row >= last {
        return doc.len();
    }
    doc.index_of(row + 1, 0).saturating_sub(1)
}

/// Where the row's own line ends, newline included.
fn line_break_end(doc: &Doc, row: usize) -> usize {
    let last = doc.line_count().saturating_sub(1);
    if row >= last { doc.len() } else { doc.index_of(row + 1, 0) }
}

/// First character of the row that is not a space or a tab.
fn first_non_blank(doc: &Doc, row: usize) -> Option<usize> {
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
fn words(doc: &Doc, from: usize, count: usize, direction: Direction) -> usize {
    let mut at = from;
    for _ in 0..count {
        match direction {
            Direction::Forward => {
                let start = class_at(doc, at);
                if let Some(class) = start {
                    while at < doc.len() && class_at(doc, at) == Some(class) {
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
                    while at > 0 && class_at(doc, doc.prev_char(at)) == class {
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
                while at < doc.len() && class_at(doc, at) == class {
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
