//! Building the text model behind a plain body.
//!
//! The viewer draws from a [`Doc`] and a [`TabState`]: the file mapping for a read-only tab,
//! an in-memory rope for a writable one, and the caret and folds a configuration switch left
//! behind. None of that needs the shell, so it lives beside the plain configuration instead of
//! on `App`; the body controller only calls it before borrowing the model for the frame.

use std::path::Path;

use silens::types::document::TextData;

use crate::{Snapshot, TabState};

use super::doc::Doc;

/// Make sure `state` has a text model for the current read-only guard, then restore the place
/// the session handed over.
///
/// A read-only tab paints from the file mapping where one can be opened; one without a
/// mapping (an untitled buffer or an archive member) is built from the loaded window text. A
/// writable tab loads the whole file into a rope. The saved snapshot is taken from the clean
/// model once, because taking it from the window made a CRLF file look modified for ever.
pub(super) fn prepare_model(
    state: &mut TabState, text: &TextData, path: Option<&Path>, read_only: bool,
) {
    if read_only && state.edit.editor.is_none() {
        // Re-map on demand: a save drops the mapping (Windows will not write a mapped file),
        // so coming back to a read-only tab has to be able to build it again from the path.
        if state.file.mapped.is_none()
            && let Some(path) = path
            && let Ok(mapped) = crate::app::mapped::Mapped::open(path)
        {
            state.file.mapped = Some(std::sync::Arc::new(mapped));
        }
        if let Some(mapped) = state.file.mapped.clone() {
            state.edit.editor = Some(Doc::from_mapped(mapped));
        }
    }
    if state.edit.editor.is_none() {
        let created = if !read_only
            && let Some(path) = path
            && let Ok(loaded) = Doc::load(path)
        {
            loaded
        } else {
            Doc::new(text.text.clone())
        };
        if !state.edit.dirty {
            state.edit.saved = Snapshot::of(&created.text(), text.crlf);
        }
        state.edit.editor = Some(created);
    }
    let Some(doc) = state.edit.editor.as_mut() else {
        return;
    };
    // Put the reader back where they were: switching configurations rebuilds the document,
    // and landing on line 1 of a 150 MB file is the opposite of seamless.
    if let Some((row, column)) = state.view.keep_caret.take() {
        let caret = doc.index_of(row, column).min(doc.len());
        doc.move_caret(caret, false);
        state.view.reveal = Some(caret);
    }
    // A reload, a switch of configuration, or a save can change the line count under the
    // folds; reconciling here is what keeps a fold from pointing at a row that is gone.
    state.view.folds.sync(doc.line_count());
    // Folds the reader had when the file was last closed, once the document they name exists.
    if let Some(pairs) = state.view.folds_wanted.take() {
        state.view.folds.restore(&pairs, doc.line_count());
    }
}

#[cfg(test)]
#[path = "model_tests.rs"]
mod tests;
