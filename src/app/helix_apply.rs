//! Turning a Helix intent into a change: selections first, text second.
//!
//! Every step that is not Insert begins by working out what is selected — the anchor the
//! translator kept, and the caret the document has — because that pair *is* what `d`, `c`, `y`
//! and `p` act on. In normal mode a bare cursor means "the character under it", which is why `d`
//! on its own deletes one character without any argument.

use super::doc::Doc;
use super::helix::{Helix, InsertKind, Mode, Step};
use super::helix_motion::{first_non_blank, line_break_end, line_end, target};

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
            // The cursor is the selection, not the point after it: `l` moves the block one
            // character right, so a collapsing motion starts where the block starts. An extending
            // one grows from the end that is moving.
            let extending = extend || motion.selects();
            let head = match doc.selection() {
                Some((from, to)) if !extending => from.min(to),
                _ => doc.caret(),
            };
            let target = target(doc, head, motion, count, extend);
            if extend || motion.selects() {
                // A bare caret (no selection yet) anchors at itself: the first motion extends from
                // where the reader is looking, not from wherever the last selection ended.
                let anchor = if doc.selection().is_some() { helix.anchor() } else { head };
                select(doc, anchor, target);
                helix.set_anchor(anchor);
            } else {
                // In normal mode the cursor *is* a one-character selection: moving it moves that
                // character, and `d` deletes it without asking. A bare caret here was the bug the
                // reader hit first — nothing looked selected, so nothing looked like Helix.
                cursor(doc, helix, target);
            }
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
        Step::Collapse => {
            // `;` drops the selection back to one character *at* the moving end: in hx the cursor
            // then sits on the first character the selection had not taken yet.
            let at = doc.caret();
            let to = doc.next_char(at).max(at + 1).min(doc.len());
            select(doc, at, to);
            helix.set_anchor(at);
        }
        Step::LineUp => {
            // `X` grows the selection one line up; on the first line there is nothing above.
            let (row, _) = doc.line_col(doc.caret());
            let start = doc.index_of(row.saturating_sub(1), 0);
            let end = line_break_end(doc, row);
            select(doc, start, end);
            helix.set_anchor(start);
        }
        Step::Join => {
            // `J` pulls the next line up onto this one, with a single space between the halves.
            let (row, _) = doc.line_col(doc.caret());
            if row + 1 < doc.line_count() {
                let end = line_end(doc, row);
                let next = doc.index_of(row + 1, 0);
                let next_end = line_end(doc, row + 1);
                let tail = doc.slice(next, next_end);
                let tail = tail.trim_start();
                let separator = if tail.is_empty() { "" } else { " " };
                doc.replace_range(end, next_end, separator);
                if !tail.is_empty() {
                    doc.replace_range(end + separator.len(), end + separator.len(), tail);
                }
                done.changed = true;
                cursor(doc, helix, end);
            }
        }
        Step::Delete | Step::Change => {
            let (from, to) = selection_or_char(doc);
            if from < to {
                done.yanked = Some(doc.slice(from, to));
                doc.replace_range(from, to, "");
                done.changed = true;
            }
            cursor(doc, helix, from);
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
                cursor(doc, helix, at + text.len());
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

/// Put the cursor on `at` as Helix shows it: a selection of exactly one character.
///
/// This is the shape of normal mode. Everything downstream reads it: the painter fills that
/// cell, `selection_or_char` hands `d`/`c`/`y` that one character, and a motion moves the cell
/// rather than a bare caret — so a reader sees a block, not a line, the way `hx` looks.
fn cursor(doc: &mut Doc, helix: &mut Helix, at: usize) {
    let at = at.min(doc.len());
    helix.set_anchor(at);
    select(doc, at, at);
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
