//! Typing at every selection.
//!
//! hx has one selection model: a key typed in insert mode lands at each range, and one undo takes
//! the session back. This editor keeps the document's single caret as the primary and the other
//! ranges in `Helix::others`, so the multi-cursor half of insert mode lives here: walk the
//! selections from the bottom of the file up (an edit below never moves a selection above it),
//! apply the same edit at each, and hand the new positions back to the translator.
//!
//! The edits go through the document tool's `commit_current`, inside the undo session the
//! insert command opened, so the new positions follow from the byte counts while every keystroke
//! joins the command's single history entry.

use super::doc::Doc;
use super::helix::{Helix, Mode, Range};
use crate::configure::plain::session::PlainSession;
use crate::text_edit::TextEdit;

fn read(session: &PlainSession) -> Helix {
    super::helix_run::state(session)
}

fn write(session: &mut PlainSession, helix: Helix) {
    super::helix_run::store_state(session, helix);
}

/// The ends of the selections in document order.
fn ends(helix: &Helix) -> Vec<usize> {
    let mut all = Vec::with_capacity(1 + helix.others.len());
    all.push(helix.range.to());
    all.extend(helix.others.iter().map(|range| range.to()));
    all.sort_unstable();
    all
}

/// Edits `positions` the same way, bottom up, and returns where each cursor ends.
///
/// `edits` returns the byte range it took and the byte length it put in, so the new cursor is
/// `start + inserted`; the count of edits below a cursor is added back by the caller's loop.
/// One edit per selection: it is handed the document and the offset to work at, and returns the
/// bytes it wrote as `(start, length)` so the selection can follow them.
pub(crate) type Edit<'a> = dyn FnMut(&mut Doc, usize) -> Option<(usize, usize)> + 'a;

fn each<'a>(session: &mut PlainSession, doc: &mut Doc, edits: &mut Edit<'a>) -> bool {
    let helix = read(session);
    if helix.others.is_empty() || helix.mode != Mode::Insert {
        return false;
    }
    let ends = ends(&helix);
    // Bottom up, so an edit above never moves a cursor that is still to be served — and an edit
    // above does not shift a cursor below it, which is why the landings are already recorded in
    // the coordinates the selections were read in. Only the bytes the edits BELOW wrote move a
    // cursor, and those are added back when the positions go in document order.
    let mut raw = vec![(0usize, 0i64); ends.len()];
    for (index, at) in ends.iter().enumerate().rev() {
        let Some((start, inserted)) = edits(doc, *at) else {
            return false;
        };
        raw[index] = (start + inserted, inserted as i64 - (*at - start) as i64);
    }
    let mut landed = vec![0usize; ends.len()];
    let mut shift = 0i64;
    for (index, (here, delta)) in raw.iter().enumerate() {
        landed[index] = (*here as i64 + shift).max(0) as usize;
        shift += delta;
    }
    let mut back = helix;
    back.range = Range::point(landed[0]);
    back.others = landed[1..].iter().map(|at| Range::point(*at)).collect();
    let primary = back.range;
    write(session, back);
    doc.move_caret(primary.to().min(doc.len()), false);
    true
}

/// Remember the text of the insert session, so `.` can type it again.
pub(crate) fn typed(session: &mut PlainSession, text: &str) {
    let mut helix = read(session);
    if helix.mode != Mode::Insert {
        return;
    }
    if let Some((_, typed)) = &mut helix.last_insert {
        typed.push_str(text);
        write(session, helix);
    }
}

/// `.`: run the last insert command again and type the same text.
///
/// hx keeps the insertion and replays it at the cursor, so one `A!Esc` followed by `.` gives `!!`
/// on that line. The recording survives the replay, which is what makes `.` `.` `.` keep going.
pub(crate) fn repeat(session: &mut PlainSession, doc: &mut Doc) -> bool {
    let helix = read(session);
    let Some((kind, text)) = helix.last_insert.clone() else {
        return false;
    };
    if text.is_empty() {
        return false;
    }
    let mut state = helix;
    // Entering the insert command moves the cursor the way the original key did (`A` goes to the
    // end of the line), and the text then lands through the same path a keystroke takes.
    super::helix_multi::apply(doc, super::helix_step::Step::Insert(kind), &mut state, &[]);
    if !typing(session, doc, &text) {
        let at = state.range.to().min(doc.len());
        let _ = doc.commit_current(&[TextEdit::new(at, at, text.as_str())]);
        state.range = Range::point(at + text.len());
        super::helix_apply::sync(doc, state.range);
    }
    if let Some(leave) = state.feed(super::helix::Key::Escape) {
        super::helix_multi::apply(doc, leave, &mut state, &[]);
    }
    state.last_insert = Some((kind, text));
    write(session, state);
    true
}

/// Type `text` at every selection.
pub(crate) fn typing(session: &mut PlainSession, doc: &mut Doc, text: &str) -> bool {
    // `Ctrl-r` asks for a register, and the character that follows names it: that character is
    // consumed as the name and the register's text is typed in its place, the way hx does it.
    if super::helix_insert_keys::take_register(session) {
        let mut chars = text.chars();
        if let Some(name) = chars.next() {
            super::helix_insert_keys::insert_register(session, doc, name);
            let rest: String = chars.collect();
            if rest.is_empty() {
                return true;
            }
            return typing(session, doc, &rest);
        }
        return true;
    }
    let text = text.to_owned();
    each(session, doc, &mut |doc, at| {
        let at = at.min(doc.len());
        if std::env::var_os("SILENS_INSERT_LOG").is_some() {
            eprintln!("[insert] typing at={at} len={} text={text:?}", doc.len());
        }
        let _ = doc.commit_current(&[TextEdit::new(at, at, text.as_str())]);
        Some((at, text.len()))
    })
}

/// Backspace at every selection: the character before each cursor goes.
pub(crate) fn backspace(session: &mut PlainSession, doc: &mut Doc) -> bool {
    each(session, doc, &mut |doc, at| {
        let at = at.min(doc.len());
        let start = doc.prev_char(at);
        if start == at {
            return Some((at, 0));
        }
        let _ = doc.commit_current(&[TextEdit::new(start, at, "")]);
        Some((start, 0))
    })
}

/// Delete forward at every selection.
pub(crate) fn delete(session: &mut PlainSession, doc: &mut Doc) -> bool {
    each(session, doc, &mut |doc, at| {
        let at = at.min(doc.len());
        let end = doc.next_char(at);
        if end == at {
            return Some((at, 0));
        }
        let _ = doc.commit_current(&[TextEdit::new(at, end, "")]);
        Some((at, 0))
    })
}

/// A newline at every selection.
pub(crate) fn enter(session: &mut PlainSession, doc: &mut Doc, indent: Option<&str>) -> bool {
    let unit = indent.unwrap_or("").to_owned();
    each(session, doc, &mut |doc, at| {
        let at = at.min(doc.len());
        let mut inserted = String::from("\n");
        inserted.push_str(&unit);
        let _ = doc.commit_current(&[TextEdit::new(at, at, inserted)]);
        Some((at, 1 + unit.len()))
    })
}

/// The indent unit, typed at every selection (`Shift-tab` in hx's insert mode).
pub(crate) fn unit(session: &mut PlainSession, doc: &mut Doc, indent: Option<&str>) -> bool {
    // A file whose language has no say gets the same narrow step the indent commands use, so
    // `Shift-tab` and `>` cannot disagree about what a level is.
    let unit = indent.unwrap_or(super::helix_indent::unit_for(None)).to_owned();
    at_every_selection(session, doc, &mut |doc, at| {
        let at = at.min(doc.len());
        let _ = doc.commit_current(&[TextEdit::new(at, at, unit.as_str())]);
        Some((at, unit.len()))
    })
}

/// Run `edit` at every selection, or at the one caret when there is a single selection.
///
/// `each` only serves the several-selection case, because that is where the position bookkeeping
/// lives; a single selection edits straight at the document caret and leaves it where the edit
/// landed.
pub(crate) fn at_every_selection(
    session: &mut PlainSession, doc: &mut Doc, edit: &mut Edit<'_>,
) -> bool {
    if each(session, doc, edit) {
        return true;
    }
    let helix = read(session);
    if helix.mode != Mode::Insert {
        return false;
    }
    let at = doc.caret();
    let Some((start, inserted)) = edit(doc, at) else {
        return false;
    };
    let landed = (start + inserted).min(doc.len());
    let mut back = helix;
    back.range = Range::point(landed);
    back.others.clear();
    write(session, back);
    doc.move_caret(landed, false);
    true
}

/// Backspace and Delete, at every selection when there are several.
///
/// One selection falls through to the single-caret helpers, which keep the editor's own
/// indentation rules; with several, the plain byte edit is what hx does at each range.
pub(crate) fn key(
    session: &mut PlainSession, doc: &mut Doc, key: egui::Key, indent: Option<&str>,
) -> bool {
    match key {
        egui::Key::Backspace => {
            if !backspace(session, doc) {
                super::auto_pair::backspace(doc);
            }
            true
        }
        egui::Key::Delete => {
            if !delete(session, doc) {
                let (from, to) =
                    doc.selection().unwrap_or_else(|| (doc.caret(), doc.next_char(doc.caret())));
                let _ = doc.commit_deleting(crate::text_edit::TextEdit::new(from, to, ""));
            }
            true
        }
        egui::Key::Enter => {
            if !enter(session, doc, indent) {
                super::auto_indent::enter(doc, indent);
            }
            true
        }
        _ => false,
    }
}
