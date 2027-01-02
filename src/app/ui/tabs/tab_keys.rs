//! Tab as an editing key: indentation in a plain editor, left to an editable rendered page, and
//! swallowed only in a non-editable view.
//!
//! The behaviour is JetBrains': Tab inserts one indentation step at the caret, Shift+Tab takes
//! one back, and with more than one line selected both of them move the whole selection. The step
//! itself is a setting — `tab_width` spaces, or one real tab (`indent_tabs`).
//!
//! The old version replaced the caret's line with an indented copy of itself, which is why the
//! caret jumped to the end of the line: the text under it had been thrown away and put back.

use crate::configure::Mode;
use crate::configure::input_facts::InputFacts;

impl crate::App {
    /// Tab in the plain editor: indent, or swallow the key in a non-editable view.
    pub(crate) fn tab_key(&mut self, ctx: &egui::Context, input: &InputFacts<'_>) {
        let (command, shift) = (input.modifiers().command, input.modifiers().shift);
        if command || !input.pressed(egui::Key::Tab) {
            return;
        }
        // A surface that renders the file *and* edits it is a page of its own: it takes Tab where
        // the caret is, in the same edit that types the words. Eating the key here indented
        // nothing, because this handler edits rows the page does not have.
        let edits = self.active_aspect().edits();
        // egui walks the widget tree on Tab *before* any application code runs, and the first
        // widget that wants focus takes it. A focused widget makes `wants_keyboard_input` true, the
        // surface then stops reading keys — arrows and typing alike — and the reader had to click
        // back into the text before anything worked again. Cancelling the walk here, before a
        // widget has run this frame, is the only place early enough to stop it.
        ctx.memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
        // The completion list takes the key out of this frame's events itself (`complete_keys`), but
        // that happens later, inside the body: without the guard here the line was indented *and*
        // the candidate was taken, which put the word in the wrong place.
        let completing = self.state.get(self.active).is_some_and(|state| state.view.complete.open);
        // hx keeps Tab while it keeps the keys: in insert mode the insert key table types the
        // indent unit at every cursor (`helix_insert_keys::chord`), the completion list takes the
        // key when it is open, and elsewhere there is no line to indent. The classic step below is
        // the plain editor's, and running it too indented the line *and* typed the unit — the
        // reader's `Shift-tab` in insert put five spaces in front of the text.
        if let Some(mode) = self
            .session()
            .filter(|session| super::helix_run::enabled(session))
            .map(super::helix_run::current_mode)
        {
            if mode != super::helix::Mode::Insert {
                input.retain(|event| {
                    !matches!(
                        event,
                        crate::configure::input::InputEvent::Key {
                            key: crate::configure::input::Key::Tab,
                            ..
                        }
                    )
                });
            }
            return;
        }
        match self.mode {
            Mode::Edit if !completing => {
                let unit = self.settings.indent_unit();
                self.reindent(if shift { -1 } else { 1 }, &unit);
            }
            // An editable page draws the file itself and answers keys from the caret it shows.
            Mode::View if edits => {}
            // A view has nothing to indent, and nothing past this point may see the key.
            Mode::View => input.retain(|event| {
                !matches!(
                    event,
                    crate::configure::input::InputEvent::Key {
                        key: crate::configure::input::Key::Tab,
                        ..
                    }
                )
            }),
            _ => {}
        }
    }
    /// Tab / Shift+Tab in an editable document.
    ///
    /// The model is the document, so the change goes *there*; the old version edited the loaded
    /// window, and the change was discarded on the next model rebuild.
    pub(crate) fn reindent(&mut self, direction: i32, unit: &str) {
        let Some(doc) =
            self.state.get_mut(self.active).and_then(|state| state.edit.editor.as_mut())
        else {
            return;
        };
        if doc.mapped_arc().is_some() {
            return;
        }
        let caret = doc.caret();
        let rows = match doc.selection() {
            // A selection that ends at a line start stops on the line before it: Tab should not
            // add indentation to a line the reader did not touch.
            Some((from, to)) => {
                let (first, _) = doc.line_col(from);
                let (last, column) = doc.line_col(to);
                (first, if column == 0 && last > first { last - 1 } else { last })
            }
            None => {
                let (row, _) = doc.line_col(caret);
                (row, row)
            }
        };
        if rows.0 != rows.1 {
            indent_rows(doc, rows.0, rows.1, direction, unit);
        } else if direction > 0 {
            let (from, to) = doc.selection().unwrap_or((caret, caret));
            let _ = doc.commit_typing(crate::app::doc::TextEdit::new(from, to, unit));
        } else {
            unindent_before(doc, caret, unit);
        }
        self.note_edit_changed(self.active);
    }
}

/// Add (`direction > 0`) or remove one indentation step on every row in `first..=last`.
///
/// Rows are edited from the bottom up so the offsets of the rows above stay valid, and the caret
/// moves with the text it sits in.
pub(crate) fn indent_rows(
    doc: &mut crate::app::doc::Doc, first: usize, last: usize, direction: i32, unit: &str,
) {
    let mut caret = doc.caret();
    let mut edits = Vec::new();
    for row in (first..=last).rev() {
        let start = doc.index_of(row, 0);
        let width = indentation(doc, row, unit);
        if direction > 0 {
            edits.push(crate::app::doc::TextEdit::new(start, start, unit));
            if start <= caret {
                caret += unit.len();
            }
        } else if width > 0 {
            edits.push(crate::app::doc::TextEdit::new(start, start + width, ""));
            caret = caret.saturating_sub((start + width).min(caret) - start);
        }
    }
    if !edits.is_empty() {
        let _ = doc.commit_current(&edits);
    }
    doc.move_caret(caret, false);
}

/// How many bytes of whitespace one step takes off the front of `row` (never past the indentation).
fn indentation(doc: &crate::app::doc::Doc, row: usize, unit: &str) -> usize {
    let line = doc.line_text(row);
    if unit.starts_with('\t') {
        // Tabs are one step each, but a line indented with spaces still has a step to take: one
        // tab stop is whatever the reader set, so take up to that many spaces.
        if line.starts_with('\t') {
            return 1;
        }
        return line.bytes().take_while(|byte| *byte == b' ').count().min(8);
    }
    let spaces = line.bytes().take_while(|byte| *byte == b' ').count();
    if spaces > 0 { spaces.min(unit.len()) } else { line.starts_with('\t') as usize }
}

/// Shift+Tab with one line selected: take one step of indentation off just before the caret.
fn unindent_before(doc: &mut crate::app::doc::Doc, caret: usize, unit: &str) {
    let (row, _) = doc.line_col(caret);
    let start = doc.index_of(row, 0);
    if caret <= start {
        return;
    }
    let width = indentation(doc, row, unit).min(caret - start);
    if width > 0 {
        let _ = doc.commit_current(&[crate::app::doc::TextEdit::new(caret - width, caret, "")]);
    }
}

#[cfg(test)]
#[path = "tab_keys_tests.rs"]
mod tests;
