//! The App side of the viewer: tabs, models, and what to persist after a frame.
//!
//! `viewer.rs` knows how to draw and edit one document; this file knows which document,
//! where its text comes from, and how the result reaches the save path.

use super::doc::Doc;
use super::viewer::{ViewSettings, view};
use crate::*;
impl crate::App {
    /// Draw the active tab through the unified viewer.
    pub(crate) fn viewer_body(&mut self, ui: &mut egui::Ui, editable: bool) {
        let index = self.active;
        let font_size = self.body_size();
        // One search per query change; the frame only reads the cache.
        let matches = self.current_matches().to_vec();
        let current_match = self.find.current;
        let highlight = self.active_highlight_suffix();
        // While the find bar is open, Enter belongs to it, not to the document.
        let block_enter = self.find.open;
        let Some(doc) = self.tabs.get_mut(index) else {
            return;
        };
        let path = match doc.source() {
            Source::Direct(path) => Some(path.clone()),
            _ => None,
        };
        // The *document's* size decides the backend. Using the loaded window's length
        // gave an 80 MB file a 64 KB model, which is why scrolling stopped at line 544.
        let file_size = doc.size();
        let Data::Text(text) = doc.data_mut() else {
            return;
        };
        let Some(state) = self.state.get_mut(index) else {
            return;
        };
        // The document is built once per tab; a reload clears it (see `reload_tab`).
        // When the loaded window is not the whole file, the model reads the file so
        // the reader can browse and edit all of it, not just 64 KB.
        let whole_loaded = text.eof;
        // The backend follows the *size*, not how much happens to be loaded: a 7 MB
        // `Whole` buffer scanned its way to every caret offset (`char_indices().nth`),
        // which cost ~100 ms per keystroke.
        let big = file_size > super::text_source::ROPE_THRESHOLD as u64 || !whole_loaded;
        let doc_state = state.editor.get_or_insert_with(|| {
            if big
                && let Some(path) = path.as_deref()
                && let Ok(loaded) = Doc::load(path)
            {
                return loaded;
            }
            Doc::new(text.text.clone())
        });
        state.edit_pending = false;
        // A different appearance means different colours baked into every galley.
        if state.cached_dark != crate::theme::snapshot_is_dark() {
            state.cached_dark = crate::theme::snapshot_is_dark();
            state.rows.clear();
        }
        let settings = &mut ViewSettings {
            font_size,
            palette: theme::active(),
            offset: state.edit_offset,
            editable,
            highlight,
            matches: &matches,
            current_match,
            rows: &mut state.rows,
            block_enter,
        };
        let outcome = view(ui, doc_state, index, settings);
        if outcome.changed {
            // A small document keeps its window in step; a roped one is authoritative and
            // comparing it would copy every byte (see the window/file table in
            // docs/architecture.md).
            let synced = whole_loaded && text.text.len() <= super::text_source::ROPE_THRESHOLD;
            let differs = synced && text.text != *doc_state.text();
            if synced {
                text.text = doc_state.text().into_owned();
                text.rebuild_lines();
            }
            if differs || !synced {
                state.dirty = true;
            }
            state.baseline_len = text.text.len();
        }
        if std::env::var_os("JUST_OPEN_TIMING").is_some() {
            eprintln!("[viewer] offset={:.1}", outcome.offset);
        }
        state.edit_offset = outcome.offset;
    }
}
