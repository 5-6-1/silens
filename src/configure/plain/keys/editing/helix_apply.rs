//! Applying one helix step to the document.
//!
//! The range in [`Helix`] is the truth: a step moves it, edits through it, and then the range is
//! copied back onto the document's caret and selection so the editor draws and types where helix
//! says. `d`, `c`, `y` act on the range's `min_width_1` — an empty range still covers the
//! character it sits on, which is why `d` alone deletes one character.
use super::doc::Doc;
use super::helix::{Helix, InsertKind, Mode, Motion, Range, Step};
use super::helix_lines::{insert_point, join, line_bounds, select_line};
use super::helix_motion;
use crate::text_edit::TextEdit;

// `helix_indent` reads the break through this module; keep the path it already uses.
pub(crate) use super::helix_lines::line_break_start;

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
    /// `gw`: the caller opens the label list, because only it has the context the labels live in.
    pub(crate) label: bool,
}

pub(crate) fn apply(doc: &mut Doc, step: Step, helix: &mut Helix, clipboard: Option<&str>) -> Done {
    let mut done = Done::default();
    // `g.` wants the spot the change started at, so read the range before the step moves it.
    let before = helix.range.from();
    match step {
        Step::Move { motion, count } => {
            helix.range = helix_motion::apply(doc, helix.range, motion, count, false);
            sync(doc, helix.range);
        }
        Step::Extend { motion, count } => {
            helix.range = extend(doc, helix.range, motion, count);
            sync(doc, helix.range);
        }
        Step::Collapse => {
            // hx's `collapse_selection` keeps the cursor, and the cursor of a forward range is the
            // character before its head — `w;` on "one two three" lands on the blank, not on `t`.
            let at = helix.range.cursor(doc);
            helix.range = Range::point(at);
            sync(doc, helix.range);
        }
        Step::Line { count } => {
            helix.range = select_line(doc, helix.range, count);
            sync(doc, helix.range);
        }
        Step::GotoWord => done.label = true,
        Step::SelectMode => {
            // hx's `select_mode` only switches mode, because its normal-mode selection is already
            // one character wide. This port keeps a point there, so an empty range becomes the
            // block here and a range that already covers text is left exactly as it was —
            // extending the latter ate the comma after a match in `A-*` + `v n c`.
            helix.range = widen(doc, helix.range);
            helix.others = helix.others.iter().map(|range| widen(doc, *range)).collect();
            sync(doc, helix.range);
        }
        Step::LineBounds => {
            helix.range = line_bounds(doc, helix.range);
            sync(doc, helix.range);
        }
        Step::Delete | Step::Change | Step::Yank | Step::DeleteNoyank | Step::ChangeNoyank => {
            // hx's `delete_by_selection` takes every range exactly as it is: a linewise `x`
            // already reaches past the line break, so nothing is extended here. `c` then opens a
            // line above the cursor, which is what keeps `x c` on "abc\ndef" at "\ndef".
            let (from, to) = helix.range.min_width_1(doc);
            let text = doc.slice(from, to);
            // `Alt-d` and `Alt-c` leave the register alone: hx spells them `_noyank`.
            let noyank = matches!(step, Step::DeleteNoyank | Step::ChangeNoyank);
            match step {
                Step::Yank => done.yanked.push(text),
                _ => {
                    // `c` types after it deletes, and hx's `u` takes the delete and the typing back
                    // together. The session therefore opens here, before the removal, instead of
                    // when the arm switches to insert: opening it afterwards left the delete in the
                    // previous undo group, so one `c … Escape` needed two presses of `u`.
                    if matches!(step, Step::Change | Step::ChangeNoyank) {
                        doc.begin_session();
                    }
                    if from < to {
                        let _ = doc.commit_current(&[TextEdit::new(from, to, "")]);
                        done.changed = true;
                        if !noyank {
                            done.yanked.push(text);
                        }
                        // hx's `change_selection` on whole lines deletes the line and then opens
                        // one above the cursor (`open(Open::Above)`), so `x c` leaves an empty
                        // line to type on instead of eating the break: "abc\ndef" + `xc` is
                        // "\ndef", not "def".
                        if helix.range.linewise && matches!(step, Step::Change | Step::ChangeNoyank)
                        {
                            let _ = doc.commit_current(&[TextEdit::new(from, from, "\n")]);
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
                let _ = doc.commit_current(&[TextEdit::new(from, to, &text)]);
                done.changed = true;
                // hx selects what it wrote — `lyhR` on "ab" leaves "bb" with the cursor on the
                // first `b`, not after it.
                helix.range = Range::new(from, from + text.len());
                sync(doc, helix.range);
            }
        }
        Step::ReplaceChar(ch) => {
            // hx's `r` writes the character once per character the selection covers: `x r X` on
            // "abcd" fills the whole line, and a two-character selection becomes two copies.
            let (from, to) = helix.range.min_width_1(doc);
            let text: String = doc.slice(from, to).chars().map(|_| ch).collect();
            let _ = doc.commit_current(&[TextEdit::new(from, to, &text)]);
            done.changed = true;
            helix.range = Range::new(from, from + text.len());
            sync(doc, helix.range);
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
                let _ = doc.commit_current(&[TextEdit::new(from, to, &swapped)]);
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
                // hx's selection covers one character, so `p` goes after it: `ylp` gives "xyzx".
                let (from, to) = helix.range.min_width_1(doc);
                let at = if before { from } else { to };
                let _ = doc.commit_current(&[TextEdit::new(at, at, &text)]);
                done.changed = true;
                // hx selects the pasted text: `ywp` on "abc def" puts the cursor on the `a` it
                // pasted (1:5), it does not step past it.
                helix.range = Range::new(at, at + text.len());
                sync(doc, helix.range);
            }
        }
        Step::Insert(kind) => {
            // A fresh insert starts a fresh recording; `.` reads it when the session is over.
            helix.last_insert = Some((kind, String::new()));
            // `o` and `O` write their break as part of the session, not before it: hx's `u` after
            // `o X Escape` closes the line again.
            doc.begin_session();
            // `o` and `O` open a NEW line: hx inserts a break and leaves the caret there.
            let at = match kind {
                InsertKind::LineBelow => {
                    let at = line_break_start(doc, doc.line_col(helix.range.cursor(doc)).0);
                    let _ = doc.commit_current(&[TextEdit::new(at, at, "\n")]);
                    doc.next_char(at)
                }
                InsertKind::LineAbove => {
                    let at = doc.index_of(doc.line_col(helix.range.cursor(doc)).0, 0);
                    let _ = doc.commit_current(&[TextEdit::new(at, at, "\n")]);
                    at
                }
                kind => insert_point(doc, helix.range, kind),
            };
            helix.range = Range::point(at);
            sync(doc, helix.range);
            helix.set_mode(Mode::Insert);
            done.insert = true;
            // Typing goes through the insert keys, not through a step, so the change starts here.
            helix.last_change = Some(at);
        }
        Step::Join | Step::JoinSelections => {
            done.changed = join(doc, helix.range);
            helix.range = Range::point(helix.range.cursor(doc).min(doc.len()));
            sync(doc, helix.range);
        }
        Step::Undo | Step::Earlier => {
            done.changed = doc.undo();
            if !done.changed {
                // hx says the same thing for `u` and for `A-u` when there is nowhere to go.
                done.note = Some("Already at oldest change");
            }
            // `Editor::undo` already moved the caret to the change it took back; re-pinning the
            // selection to the old offset and syncing put the drawn caret back where it was, so
            // `u` looked like it undid the text but not the cursor.
            helix.range = Range::point(doc.caret());
            helix.others.clear();
            sync(doc, helix.range);
        }
        Step::Redo | Step::Later => {
            done.changed = doc.redo();
            if !done.changed {
                done.note = Some("Already at newest change");
            }
            helix.range = Range::point(doc.caret());
            helix.others.clear();
            sync(doc, helix.range);
        }
        Step::SelectAll => {
            helix.range = Range::new(0, doc.len());
            sync(doc, helix.range);
        }
        Step::Trim => super::helix_trim::trim(doc, helix),
        Step::SwitchTab { forward } => done.tab = Some(forward),
        Step::CopyOnNextLine { .. }
        | Step::CopyOnPrevLine { .. }
        | Step::KeepPrimary
        | Step::FlipSelections
        | Step::ForwardSelections
        | Step::RemovePrimary
        | Step::MergeSelections
        | Step::MergeConsecutive
        | Step::ShrinkToLineBounds
        | Step::SearchSelection
        | Step::SearchSelectionWord
        | Step::RotateForward
        | Step::RotateBackward
        | Step::AlignSelections
        | Step::RotateSelections { .. } => {}
        // `z j` / `z k` are handled by the caller: the window scrolls, the document does not.
        Step::ScrollView(_) => {}
        // `z c` / `z o` / `z a` / `z M` / `z R`: the folds belong to the tab, not the document.
        Step::Fold(_) => {}
        Step::LastChange => {
            // hx's `goto_last_modification` collapses onto the point the change started at.
            if let Some(at) = helix.last_change {
                helix.range = Range::point(at.min(doc.len()));
                sync(doc, helix.range);
            }
        }
        Step::Leave => doc.end_session(),
    }
    // hx leaves SELECT mode as soon as a command edits the text; the range stays.
    if done.changed && helix.mode == Mode::Select {
        helix.set_mode(Mode::Normal);
    }
    // A change made in normal mode starts where its range was; the insert arm above set its own.
    if done.changed && helix.mode == Mode::Normal {
        helix.last_change = Some(before);
    }
    done
}

/// Mirrors the range onto the document, so drawing and typing follow helix.
///
/// The document keeps an anchor and one caret, and the caret is the block hx draws. A
/// backwards range (`b` leaves anchor 6, head 4) has to put the caret at `from`, or the block
/// sat on the word's last character instead of its first.
pub(crate) fn sync(doc: &mut Doc, range: Range) {
    let from = range.from().min(doc.len());
    let to = range.to().min(doc.len());
    if range.head < range.anchor {
        doc.move_caret(to, false);
        if to != from {
            doc.move_caret(from, true);
        }
    } else {
        doc.move_caret(from, false);
        if to != from {
            doc.move_caret(to, true);
        }
    }
}

/// hx's `extend_word_impl`: the word motion decides where the caret goes and the anchor stays,
/// which is what makes `w` in Select mode grow the selection instead of replacing it.
/// hx's `select_mode`: a point becomes the one-character block its normal mode already has.
fn widen(doc: &Doc, range: Range) -> Range {
    if range.from() != range.to() || range.to() >= doc.len() {
        return range;
    }
    Range::new(range.anchor, doc.next_char(range.to()))
}

fn extend(doc: &Doc, range: Range, motion: Motion, count: usize) -> Range {
    let moved = helix_motion::apply(doc, range, motion, count, true);
    let word = matches!(
        motion,
        Motion::WordNext
            | Motion::WordPrev
            | Motion::WordEnd
            | Motion::LongWordNext
            | Motion::LongWordPrev
            | Motion::LongWordEnd
    );
    if word {
        // hx measures `vww` as one word further each time: the head lands on the far end of the
        // word motion, not one character short of it.
        if moved.head >= moved.anchor {
            Range::new(range.anchor, moved.to())
        } else {
            // A backward word motion keeps the whole character the caret sits on, which is why
            // `v b` in the middle of "one" takes the three characters, not two.
            Range::new(range.min_width_1(doc).1, moved.from())
        }
    } else {
        moved
    }
}
