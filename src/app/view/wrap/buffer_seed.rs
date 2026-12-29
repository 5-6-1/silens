//! The buffer a tab needs whichever side is showing.

use crate::*;

impl App {
    /// Make sure a tab whose configuration edits has its buffer, whichever side is showing.
    ///
    /// The page and the source are one document, so the buffer belongs to the tab, not to the
    /// side: a page without a buffer cannot be typed on, and `--cmd select` had nothing to name.
    /// This is the render side's own copy of the small part of `viewer_body`'s build it needs;
    /// the edit side still owns the full build (folds, reveal, mapping).
    pub(crate) fn ensure_buffer(&mut self) {
        let index = self.active;
        if !self.active_aspect().edits()
            || self.is_read_only()
            || self.state.get(index).is_some_and(|state| state.edit.editor.is_some())
        {
            return;
        }
        let Some(doc) = self.tabs.get(index) else {
            return;
        };
        let path = match doc.source() {
            Source::Direct(path) => Some(path.clone()),
            _ => None,
        };
        let Data::Text(text) = doc.data() else {
            return;
        };
        let (loaded, crlf) = (text.text.clone(), text.crlf);
        let Some(state) = self.state.get_mut(index) else {
            return;
        };
        // One construction, shared with the open path: a file becomes a rope over the whole
        // file, a buffer with no file (an untitled or routed document) keeps the loaded window.
        let (created, saved) = crate::app::edit::buffer::build(path.as_deref(), loaded, crlf);
        if !state.edit.dirty {
            state.edit.saved = saved;
        }
        state.edit.editor = Some(created);
    }
}
