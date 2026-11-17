//! Applying one helix step to the document.
//!
//! The range in [`Helix`] is the truth: a step moves it, edits through it, and then the range is
//! copied back onto the document's caret and selection so the editor draws and types where helix
//! says. `d`, `c`, `y` act on the range's `min_width_1` — an empty range still covers the
//! character it sits on, which is why `d` alone deletes one character.
use super::doc::Doc;
use super::helix::{Helix, InsertKind, Mode, Range, Step};
use super::helix_motion;

#[derive(Default)]
pub(crate) struct Done {
    pub(crate) changed: bool,
    /// One entry per selection the step took text from; hx keeps them as separate register values.
    pub(crate) yanked: Vec<String>,
    pub(crate) insert: bool,
    /// `Some(forward)` when the step asks the window to switch buffers instead of the document.
    pub(crate) tab: Option<bool>,
    /// A sentence for the prompt row, when the step has nothing to do but say why.
    pub(crate) note: Option<&'static str>,
}

pub(crate) fn apply(doc: &mut Doc, step: Step, helix: &mut Helix, clipboard: Option<&str>) -> Done {
    let mut done = Done::default();
    match step {
        Step::Move { motion, count } => {
            helix.range = helix_motion::apply(doc, helix.range, motion, count, false);
            sync(doc, helix.range);
        }
        Step::Extend { motion, count } => {
            helix.range = helix_motion::apply(doc, helix.range, motion, count, true);
            sync(doc, helix.range);
        }
        Step::Collapse => {
            // hx's `collapse_selection` keeps the cursor, and the cursor of a forward range is the
            // character before its head — `w;` on "one two three" lands on the blank, not on `t`.
            let at = helix.range.cursor(doc);
            helix.range = Range::point(at);
            sync(doc, helix.range);
        }
        Step::Line => {
            helix.range = line_range(doc, helix.range, 1);
            sync(doc, helix.range);
        }
        Step::LineUp => {
            helix.range = line_range(doc, helix.range, -1);
            sync(doc, helix.range);
        }
        Step::Delete | Step::Change | Step::Yank | Step::DeleteNoyank | Step::ChangeNoyank => {
            let (from, to) = if helix.range.linewise {
                let first = doc.line_col(helix.range.from()).0;
                let last = doc.line_col(helix.range.to()).0;
                let start = doc.index_of(first, 0);
                // `c` keeps the line break so insert mode opens on an empty line: hx's `x c` on
                // "abc\ndef" leaves "\ndef", and `x d` leaves "def".
                let end = if matches!(step, Step::Change | Step::ChangeNoyank) {
                    line_break_start(doc, last)
                } else {
                    doc.index_of(last + 1, 0)
                };
                (start, if end == 0 { doc.len() } else { end })
            } else {
                helix.range.min_width_1(doc)
            };
            let text = doc.slice(from, to);
            // `Alt-d` and `Alt-c` leave the register alone: hx spells them `_noyank`.
            let noyank = matches!(step, Step::DeleteNoyank | Step::ChangeNoyank);
            match step {
                Step::Yank => done.yanked.push(text),
                _ => {
                    if from < to {
                        doc.replace_range(from, to, "");
                        done.changed = true;
                        if !noyank {
                            done.yanked.push(text);
                        }
                    }
                    helix.range = Range::point(from);
                    sync(doc, helix.range);
                    if matches!(step, Step::Change | Step::ChangeNoyank) {
                        helix.set_mode(Mode::Insert);
                        done.insert = true;
                    }
                }
            }
        }
        Step::Replace => {
            // hx's `R` writes the yank over the selection and stays in normal mode, unlike `c`
            // which opens a hole for typing.
            let text = clipboard.unwrap_or(&helix.paste).to_owned();
            if !text.is_empty() {
                let (from, to) = helix.range.min_width_1(doc);
                doc.replace_range(from, to, &text);
                done.changed = true;
                // hx selects what it wrote — `lyhR` on "ab" leaves "bb" with the cursor on the
                // first `b`, not after it.
                helix.range = Range::new(from, from + text.len());
                sync(doc, helix.range);
            }
        }
        Step::SwitchCase | Step::ToLower | Step::UpperCase => {
            // The selection keeps its extent: `~` on "ab" leaves "AB" selected, so the next key
            // acts on the same characters. A case change can alter the byte length (`ß`), so the
            // range is rebuilt from the text that replaced it instead of being left alone.
            let (from, to) = helix.range.min_width_1(doc);
            let text = doc.slice(from, to);
            let swapped = match step {
                Step::ToLower => text.to_lowercase(),
                Step::UpperCase => text.to_uppercase(),
                _ => text
                    .chars()
                    .map(|ch| {
                        if ch.is_uppercase() {
                            ch.to_lowercase().collect::<String>()
                        } else {
                            ch.to_uppercase().collect::<String>()
                        }
                    })
                    .collect::<String>(),
            };
            if swapped != text {
                doc.replace_range(from, to, &swapped);
                done.changed = true;
                let backwards = helix.range.head < helix.range.anchor;
                let end = from + swapped.len();
                helix.range = if backwards { Range::new(end, from) } else { Range::new(from, end) };
                sync(doc, helix.range);
            }
        }
        Step::Paste { before } => {
            let text = clipboard.unwrap_or(&helix.paste).to_owned();
            if !text.is_empty() {
                // hx's normal-mode selection covers one character, so `p` goes after it while this
                // port's cursor can be a point: `y l p` on "xyz" leaves "xyzx" in hx, not "xyxz".
                let (from, to) = helix.range.min_width_1(doc);
                let at = if before { from } else { to };
                doc.replace_range(at, at, &text);
                done.changed = true;
                // hx selects the pasted text: `ywp` on "abc def" puts the cursor on the `a` it
                // pasted (1:5), it does not step past it.
                helix.range = Range::new(at, at + text.len());
                sync(doc, helix.range);
            }
        }
        Step::Insert(kind) => {
            let at = insert_point(doc, helix.range, kind);
            helix.range = Range::point(at);
            sync(doc, helix.range);
            helix.set_mode(Mode::Insert);
            done.insert = true;
        }
        Step::Join => {
            let (row, _) = doc.line_col(helix.range.cursor(doc));
            if row + 1 < doc.line_count() {
                let end = line_break_start(doc, row);
                let next = doc.index_of(row + 1, 0);
                let next_end = line_break_start(doc, row + 1);
                let tail = doc.slice(next, next_end);
                let tail = tail.trim_start();
                let separator = if tail.is_empty() { "" } else { " " };
                doc.replace_range(end, next_end, separator);
                done.changed = true;
                helix.range = Range::point(end);
                sync(doc, helix.range);
            }
        }
        Step::JoinSelections => {
            // hx's `join_selections_space` replaces each line break inside a selection with one
            // space; a selection that sits inside one line joins that line with the next one.
            let (first, _) = doc.line_col(helix.range.from());
            let mut last = doc.line_col(helix.range.to()).0;
            if first == last && last + 1 < doc.line_count() {
                last += 1;
            }
            if last > first {
                let start = doc.index_of(first, 0);
                let end = line_break_start(doc, last);
                let joined = joined_lines(&doc.slice(start, end));
                doc.replace_range(start, end, &joined);
                done.changed = true;
                helix.range = Range::point(start);
                sync(doc, helix.range);
            }
        }
        Step::Undo => {
            done.changed = doc.undo();
            helix.range = Range::point(helix.range.cursor(doc));
            sync(doc, helix.range);
        }
        Step::Redo => {
            done.changed = doc.redo();
            helix.range = Range::point(helix.range.cursor(doc));
            sync(doc, helix.range);
        }
        Step::SelectAll => {
            helix.range = Range::new(0, doc.len());
            sync(doc, helix.range);
        }
        Step::SwitchTab { forward } => done.tab = Some(forward),
        // The selection set itself changes, which the document knows nothing about.
        Step::CopyOnNextLine
        | Step::CopyOnPrevLine
        | Step::KeepPrimary
        | Step::FlipSelections
        | Step::ForwardSelections
        | Step::RemovePrimary
        | Step::MergeSelections
        | Step::MergeConsecutive
        | Step::ShrinkToLineBounds
        | Step::SearchSelection
        | Step::RotateForward
        | Step::RotateBackward => {}
        Step::Leave => {}
    }
    done
}

/// A run of lines with each line break turned into one space, which is what `Alt-J` writes.
///
/// hx trims the whitespace around each line break and leaves a single space; an empty line adds
/// no space of its own.
fn joined_lines(text: &str) -> String {
    let mut pieces = text.split('\n');
    let mut joined = pieces.next().unwrap_or_default().trim_end().to_owned();
    for line in pieces {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if !joined.is_empty() {
            joined.push(' ');
        }
        joined.push_str(line);
    }
    joined
}

/// Mirrors the range onto the document, so drawing and typing follow helix.
pub(crate) fn sync(doc: &mut Doc, range: Range) {
    let from = range.from().min(doc.len());
    let to = range.to().min(doc.len());
    doc.move_caret(from, false);
    if to != from {
        doc.move_caret(to, true);
    }
}

/// `x`: the whole line, and each further `x` another line down. `grow < 0` grows upwards (`X`).
fn line_range(doc: &Doc, range: Range, grow: isize) -> Range {
    let (first, _) = doc.line_col(range.from());
    // x takes the line the cursor is on; pressing it again takes one more line, never the
    // same one twice. The range is marked linewise, so d also removes the newline.
    // A fresh press takes the line the cursor is on; a press with the line already marked
    // takes one more, which is how xx walks down the file.
    let covered = if range.is_empty() { first } else { doc.line_col(range.to()).0 };
    let top = if grow < 0 { first.saturating_sub(1) } else { first };
    let bottom = if grow < 0 {
        covered
    } else if range.linewise {
        (covered + 1).min(doc.line_count().saturating_sub(1))
    } else {
        covered
    };
    let mut out = Range::new(doc.index_of(top, 0), line_break_start(doc, bottom));
    out.linewise = true;
    out
}

pub(crate) fn line_break_start(doc: &Doc, row: usize) -> usize {
    let next = doc.index_of(row + 1, 0);
    if next == 0 { doc.len() } else { doc.prev_char(next) }
}

fn insert_point(doc: &Doc, range: Range, kind: InsertKind) -> usize {
    let (row, _) = doc.line_col(range.cursor(doc));
    match kind {
        InsertKind::Before => range.from(),
        InsertKind::After => doc.next_char(range.to().saturating_sub(1).max(range.from())),
        InsertKind::LineStart => doc.index_of(row, 0),
        InsertKind::LineEnd => line_break_start(doc, row),
        InsertKind::LineBelow => {
            let end = line_break_start(doc, row);
            if end == doc.len() { doc.len() } else { doc.next_char(end) }
        }
        InsertKind::LineAbove => doc.index_of(row, 0),
    }
}
