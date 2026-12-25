//! Moving the one caret: what a page asks for when it names a byte.
//!
//! A page that edits in place never keeps a cursor of its own — it reports the byte a click landed
//! on and the shell moves the editor's caret, which is what typing, undo and the status bar read.
//! These two commands are that bridge, and they live apart from the modal frames because they run
//! while a body is being drawn, not after it.

use crate::*;

impl App {
    /// Put the caret on a byte, keeping the far end of a selection when a drag asks for it.
    pub(crate) fn move_caret(&mut self, at: usize, extend: bool) {
        if let Some(state) = self.state.get_mut(self.active)
            && let Some(doc) = state.edit.editor.as_mut()
        {
            doc.move_caret(at.min(doc.len()), extend);
        }
    }

    /// Select a span a page knows as a whole: a word under a double click, a line under a triple
    /// one, the whole `![alt](src)` of a picture.
    pub(crate) fn select_span(&mut self, span: std::ops::Range<usize>) {
        if let Some(state) = self.state.get_mut(self.active)
            && let Some(doc) = state.edit.editor.as_mut()
        {
            let start = span.start.min(doc.len());
            let end = span.end.min(doc.len());
            doc.move_caret(start, false);
            doc.move_caret(end, true);
        }
    }
}
