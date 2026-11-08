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
        // Needed when a read-only view must decide whether the reader reached the end of the
        // loaded window; taken before the viewer consumes the space.
        let viewport = ui.available_height();
        // One search per query change; the frame only reads the cache.
        let matches = self.current_matches().to_vec();
        let current_match = self.find.current;
        let highlight = self.active_highlight_suffix();
        // While the find bar is open, Enter belongs to it, not to the document.
        let block_enter = self.find.open;
        // The configuration's typography, read before anything is borrowed mutably.
        let font = self.body_font();
        // Read-only means "too large to load whole", which the model construction below obeys.
        let read_only = CONFIGURES[self.resolved_config()].read_only();
        let wrap_on = self.body_wrap();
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
        // One backend: the model always reads the whole file through the rope.
        let big = true;
        let _ = (file_size, whole_loaded);
        // A read-only configuration exists exactly because the file is too large to load: the
        // model is built from the window that is loaded, and the window grows as the reader
        // scrolls (`maybe_extend`). Everything else keeps the whole file in the rope.
        let doc_state = state.editor.get_or_insert_with(|| {
            if big
                && !read_only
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
            font,
            palette: theme::active(),
            offset: state.edit_offset,
            x_offset: state.x_offset,
            editable,
            highlight,
            matches: &matches,
            current_match,
            rows: &mut state.rows,
            block_enter,
            // No row cap any more: the index is measured a budget at a time, so even a 500 MB
            // file becomes wrap-ready after a few seconds of frames.
            wrap_enabled: wrap_on,
            wrap_cache: &mut state.wrap_cache,
            followed: &mut state.followed_caret,
        };
        let outcome = view(ui, doc_state, index, settings);
        if outcome.changed || doc_state.take_changed() {
            // The model owns the text; comparing it with the window would copy every byte
            // (see the window/file table in docs/architecture.md).
            state.dirty = true;
            // Anything derived from the text is stale now. The wrap index is *patched*
            // rather than dropped: re-measuring the caret's row costs a millisecond, while
            // rebuilding costs seconds on a big file — and that used to run on every key.
            self.next_gen = self.next_gen.wrapping_add(1);
            state.generation = self.next_gen;
            let rows = doc_state.line_count();
            match state.wrap_cache.as_mut() {
                Some(map) if map.rows() == rows => {
                    let row = doc_state.line_col(doc_state.caret()).0;
                    map.note_row_changed(doc_state, row);
                }
                _ => state.wrap_cache = None,
            }
            // The model is the document now; its length is what the save path compares.
            state.baseline_len = doc_state.len();
        }
        if std::env::var_os("JUST_OPEN_TIMING").is_some() {
            eprintln!("[viewer] offset={:.1}", outcome.offset);
        }
        state.edit_offset = outcome.offset;
        state.x_offset = outcome.x_offset;
        // A read-only document holds only a window of the file. Once the reader reaches the
        // end of that window, append the next chunk and rebuild the model from it: this is what
        // makes a 40 MB file scrollable past its first window without ever loading it whole.
        let windows_left = self.tabs.get(index).is_some_and(|doc| match doc.data() {
            Data::Text(text) => !text.eof,
            _ => false,
        });
        if read_only && windows_left {
            let row = crate::app::text_util::row_height(font_size);
            let bottom = state.edit_offset + viewport + row;
            let loaded = doc_state.line_count() as f32 * row;
            if bottom >= loaded {
                let source = self.tabs.get(index).map(|doc| doc.source().clone());
                if let Some(source) = source {
                    self.maybe_extend(index, &source);
                }
                // The window grew: the model is rebuilt from it on the next frame, and the
                // scroll offset is kept so the reader stays where they were.
                if let Some(state) = self.state.get_mut(index) {
                    state.editor = None;
                }
            }
        }
    }
}
