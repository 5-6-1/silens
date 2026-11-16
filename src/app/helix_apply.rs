//! What a Helix step does to a document: the only place the mode touches text.
//!
//! Motions are answered in bytes because that is what the rope speaks; a motion that cannot move
//! still covers one character, so `x` at the end of a line deletes something rather than nothing.

use super::doc::Doc;
use super::helix::{Insert, Motion, Step};

/// What one step did, for the caller to put on the clipboard or the undo stack.
pub(crate) struct Done {
    pub(crate) changed: bool,
    pub(crate) yanked: Option<String>,
    /// The step left the editor waiting for text (`c`, `i`, `o` and friends).
    pub(crate) insert: bool,
}

/// Apply one step. `clipboard` is the text `p` would paste, when the caller has it.
pub(crate) fn apply(doc: &mut Doc, step: Step, clipboard: Option<&str>) -> Done {
    let mut done = Done { changed: false, yanked: None, insert: false };
    let caret = doc.caret();
    match step {
        Step::Escape => doc.move_caret(caret, false),
        Step::Move { motion, count, extend } => {
            if count == 0 {
                // `v` on its own: the selection starts where the caret stands.
                doc.move_caret(caret, extend);
            } else {
                doc.move_caret(target(doc, motion, count), extend);
            }
        }
        Step::Delete { motion, count } => {
            if let Some((from, to)) = range(doc, motion, count) {
                doc.replace_range(from, to, "");
                done.changed = true;
            }
        }
        Step::Change { motion, count } => {
            if let Some((from, to)) = range(doc, motion, count) {
                doc.replace_range(from, to, "");
                done.changed = true;
            }
            done.insert = true;
        }
        Step::Yank { motion, count } => {
            if let Some((from, to)) = range(doc, motion, count) {
                done.yanked = Some(doc.slice(from, to));
                doc.move_caret(from, false);
            }
        }
        Step::Paste { before, count } => {
            if let Some(text) = clipboard {
                let at = if before { selection_start(doc) } else { doc.next_char(caret) };
                doc.move_caret(at, false);
                for _ in 0..count.max(1) {
                    doc.insert(text);
                }
                done.changed = true;
            }
        }
        Step::Insert(kind) => {
            let (line, _) = doc.line_col(caret);
            done.insert = true;
            match kind {
                Insert::Before => {}
                Insert::After => doc.move_caret(doc.next_char(caret), false),
                Insert::LineStart => {
                    let start = doc.index_of(line, 0);
                    doc.move_caret(start, false);
                }
                Insert::LineEnd => {
                    let end = row_end(doc, line);
                    doc.move_caret(end, false);
                }
                Insert::LineBelow => {
                    let end = row_end(doc, line);
                    doc.move_caret(end, false);
                    doc.insert("\n");
                    done.changed = true;
                }
                Insert::LineAbove => {
                    let start = doc.index_of(line, 0);
                    doc.move_caret(start, false);
                    doc.insert("\n");
                    doc.move_caret(start, false);
                    done.changed = true;
                }
            }
        }
    }
    done
}

fn selection_start(doc: &Doc) -> usize {
    doc.selection().map_or(doc.caret(), |(from, _)| from)
}

/// The byte just before the row's line break — where `A` and `o` continue a line.
fn row_end(doc: &Doc, line: usize) -> usize {
    let start = doc.index_of(line, 0);
    let next = doc.index_of(line + 1, 0);
    let end = next.saturating_sub(1);
    // `index_of(line + 1, 0)` is past the end on the last row.
    if end < start { doc.len() } else { end }
}

/// The byte range an operator covers: the selection when there is one, else the motion.
fn range(doc: &Doc, motion: Option<Motion>, count: usize) -> Option<(usize, usize)> {
    if let Some((from, to)) = doc.selection() {
        return Some((from, to));
    }
    // A whole line is measured from its start, wherever the caret sits on it.
    if motion == Some(Motion::Line) {
        let (line, _) = doc.line_col(doc.caret());
        let start = doc.index_of(line, 0);
        let next = doc.index_of(line + 1, 0);
        let end = if next > start { next } else { doc.len() };
        return Some((start, end));
    }
    let motion = motion?;
    let from = doc.caret();
    let to = target(doc, motion, count.max(1));
    let (from, to) = (from.min(to), from.max(to));
    // A motion that does not move still covers one character, so `x` deletes something.
    Some((from, if to > from { to } else { doc.next_char(from) }))
}

/// Where a motion lands, in bytes.
fn target(doc: &Doc, motion: Motion, count: usize) -> usize {
    let caret = doc.caret();
    match motion {
        Motion::Left => {
            let mut at = caret;
            for _ in 0..count {
                at = doc.prev_char(at);
            }
            at
        }
        Motion::Right => {
            let mut at = caret;
            for _ in 0..count {
                at = doc.next_char(at);
            }
            at
        }
        Motion::Up | Motion::Down => {
            let (line, column) = doc.line_col(caret);
            let line = if motion == Motion::Down {
                (line + count).min(doc.line_count().saturating_sub(1))
            } else {
                line.saturating_sub(count)
            };
            doc.index_of(line, column)
        }
        Motion::LineStart => {
            let (line, _) = doc.line_col(caret);
            doc.index_of(line, 0)
        }
        Motion::LineEnd => {
            let (line, _) = doc.line_col(caret);
            row_end(doc, line)
        }
        Motion::Line => {
            let (line, _) = doc.line_col(caret);
            let start = doc.index_of(line, 0);
            let next = doc.index_of(line + 1, 0);
            if next > start { next } else { doc.len() }
        }
        Motion::FileStart => 0,
        Motion::FileEnd => doc.offset_of_last_row(),
        Motion::GotoLine(line) => doc.index_of(line.saturating_sub(1), 0),
        Motion::WordForward => words(doc, caret, count, Direction::Forward),
        Motion::WordBack => words(doc, caret, count, Direction::Back),
        Motion::WordEnd => words(doc, caret, count, Direction::End),
        Motion::Find { target, forward, till } => find(doc, caret, target, forward, till, count),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Direction {
    Forward,
    Back,
    End,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CharClass {
    Word,
    Punctuation,
    Space,
}

fn class_at(doc: &Doc, offset: usize) -> CharClass {
    if offset >= doc.len() {
        return CharClass::Space;
    }
    let end = doc.next_char(offset);
    match doc.slice(offset, end).chars().next() {
        Some(ch) if ch.is_alphanumeric() || ch == '_' => CharClass::Word,
        Some(ch) if ch.is_whitespace() => CharClass::Space,
        Some(_) => CharClass::Punctuation,
        None => CharClass::Space,
    }
}

/// Word motions in the three classes an editor actually cares about: words, punctuation runs,
/// and the space between them.
fn words(doc: &Doc, from: usize, count: usize, direction: Direction) -> usize {
    let mut at = from;
    for _ in 0..count {
        match direction {
            Direction::Forward => {
                let start = class_at(doc, at);
                if start != CharClass::Space {
                    while class_at(doc, at) == start {
                        at = doc.next_char(at);
                    }
                }
                while at < doc.len() && class_at(doc, at) == CharClass::Space {
                    at = doc.next_char(at);
                }
            }
            Direction::Back => {
                while at > 0 && class_at(doc, doc.prev_char(at)) == CharClass::Space {
                    at = doc.prev_char(at);
                }
                let back = class_at(doc, doc.prev_char(at));
                while at > 0 && back != CharClass::Space && class_at(doc, doc.prev_char(at)) == back
                {
                    at = doc.prev_char(at);
                }
            }
            Direction::End => {
                while at < doc.len() && class_at(doc, at) == CharClass::Space {
                    at = doc.next_char(at);
                }
                let word = class_at(doc, at);
                while word != CharClass::Space && class_at(doc, doc.next_char(at)) == word {
                    at = doc.next_char(at);
                }
            }
        }
    }
    at
}

fn find(doc: &Doc, from: usize, target: char, forward: bool, till: bool, count: usize) -> usize {
    let (line, _) = doc.line_col(from);
    let start = doc.index_of(line, 0);
    let end = row_end(doc, line);
    let mut at = from;
    let mut seen = 0;
    let matches = |at: usize| doc.slice(at, doc.next_char(at)).starts_with(target);
    if forward {
        while at < end {
            at = doc.next_char(at);
            if at >= end {
                break;
            }
            if matches(at) {
                seen += 1;
                if seen == count {
                    return if till { doc.prev_char(at) } else { at };
                }
            }
        }
        from
    } else {
        let mut found = None;
        while at > start {
            at = doc.prev_char(at);
            if matches(at) {
                seen += 1;
                if seen == count {
                    found = Some(at);
                    break;
                }
            }
        }
        match found {
            Some(at) if till => doc.next_char(at),
            Some(at) => at,
            None => from,
        }
    }
}
