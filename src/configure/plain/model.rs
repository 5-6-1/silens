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

/// Bring everything derived from the text in line with an edit the viewer just reported.
///
/// The unsaved rule mirrors `App::note_edit_changed`: a different length is proof, and an equal
/// length is checked against the saved snapshot. The wrap index is patched rather than dropped
/// when its row count still matches, because re-measuring the caret's row is cheap while
/// rebuilding a big file's index costs seconds on every key.
pub(super) fn note_edit(state: &mut TabState, crlf: bool, rows_before: usize, next_gen: &mut u64) {
    let saved = state.edit.saved;
    let Some(doc) = state.edit.editor.as_mut() else {
        return;
    };
    if doc.len() != saved.len {
        state.edit.dirty = true;
    } else if state.edit.hash_job.is_none() {
        state.edit.dirty = saved.differs_from(doc, crlf);
    }
    // A new generation says everything derived from the old text is stale now.
    *next_gen = next_gen.wrapping_add(1);
    state.edit.generation = *next_gen;
    let rows = doc.line_count();
    // A fold follows the lines it covers: an edit above moves it, an edit inside opens it,
    // an edit below leaves it alone.
    let caret_row = doc.line_col(doc.caret()).0;
    state.view.folds.after_edit(caret_row, rows as i64 - rows_before as i64, rows);
    // A comment or a string may have opened or closed on the edited row, so every state
    // saved below it is a guess; the next frame walks them again.
    state.view.syntax.clear();
    match state.view.wrap_cache.as_mut() {
        Some(map) if map.rows() == rows => {
            let row = doc.line_col(doc.caret()).0;
            map.note_row_changed(doc, row);
        }
        _ => state.view.wrap_cache = None,
    }
}

#[cfg(test)]
#[path = "model_tests.rs"]
mod tests;
