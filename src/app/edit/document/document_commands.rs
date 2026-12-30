//! Commands a page or renderer hands back for the shell to run on the active buffer.
//!
//! The shell owns the window, the tab and its editor, so it is the one that decides a write is
//! allowed and records that the tab became dirty. Renderers only name the format or the span.

use crate::app::doc::TextEdit;
use crate::configure::EditRun;
use crate::configure::markdown::format::{self, Format};
use crate::*;

impl App {
    /// Whether the active tab can be written through the face it is drawn on.
    ///
    /// A page draws its own cells and blocks, so an edit comes back as a byte range; that is only
    /// honest when the configuration edits and the tab has a buffer to write into.
    pub(crate) fn can_write_through(&self) -> bool {
        self.editable()
            && self.state.get(self.active).is_some_and(|state| state.edit.editor.is_some())
    }

    /// Run one formatting command on the active Markdown source.
    ///
    /// The command edits the buffer inside one editor session (`format_selection::apply`), so one
    /// `u` takes back the markers and the inserted text together — the same rule `ms` and `>`
    /// follow.
    pub(crate) fn format_selection(&mut self, format: Format) {
        if !self.can_write_through() {
            return;
        }
        let index = self.active;
        let Some(state) = self.state.get_mut(index) else {
            return;
        };
        let Some(doc) = state.edit.editor.as_mut() else {
            return;
        };
        if format::apply(doc, format, None) {
            state.edit.dirty = true;
            self.focus_editor = true;
        }
    }

    /// The three table buttons: a row, a column, an alignment — all for the caret's own cell.
    pub(crate) fn table_command(&mut self, format: Format) {
        let index = self.active;
        let Some(state) = self.state.get_mut(index) else {
            return;
        };
        let Some(doc) = state.edit.editor.as_mut() else {
            return;
        };
        // `apply` takes the rows/columns from the caret, so the caret has to be where the reader
        // clicked; the page put it there before asking.
        if format::apply(doc, format, None) {
            state.edit.dirty = true;
        }
    }

    /// Replace `span` of the active Markdown buffer with `text`.
    ///
    /// This is the page's only way into the document. It refuses anything it cannot do exactly —
    /// a range past the end, an inverted range, or text that is already there — because a click
    /// in and out of a block must not make the tab dirty or spend an undo step. Typed characters
    /// and repeated deletions share the editor's automatic runs; every other edit is one command.
    pub(crate) fn edit_span(&mut self, span: std::ops::Range<usize>, text: &str, run: EditRun) {
        if !self.can_write_through() {
            return;
        }
        let index = self.active;
        let Some(state) = self.state.get_mut(index) else {
            return;
        };
        let Some(doc) = state.edit.editor.as_mut() else {
            return;
        };
        if span.start > span.end || span.end > doc.len() {
            return;
        }
        if doc.slice(span.start, span.end) == text {
            return;
        }
        match run {
            EditRun::Typing => {
                let _ = doc.commit_typing(TextEdit::new(span.start, span.end, text));
            }
            EditRun::Deletion => {
                let _ = doc.commit_deleting(TextEdit::new(span.start, span.end, text));
            }
            EditRun::Alone => {
                let _ = doc.commit_current(&[TextEdit::new(span.start, span.end, text)]);
            }
        }
        state.edit.dirty = true;
    }

    /// Flip the task box of the item whose line holds `at`.
    ///
    /// The box is one character in the source and one undo step, so a page whose boxes are
    /// clickable behaves like a page whose text is: what is drawn is what is stored.
    pub(crate) fn toggle_task(&mut self, at: usize) {
        if !self.can_write_through() {
            return;
        }
        let index = self.active;
        let Some(state) = self.state.get_mut(index) else {
            return;
        };
        let Some(doc) = state.edit.editor.as_mut() else {
            return;
        };
        if crate::configure::markdown::task::toggle(doc, at) {
            state.edit.dirty = true;
        }
    }
}
