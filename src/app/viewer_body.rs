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
        // The configuration's typography, read before anything is borrowed mutably.
        let font = self.body_font();
        // Asked before the document is borrowed: whether this tab paints a mapping.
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
        // One backend for an editable document: the whole file in a rope. Read-only is the
        // exception — it paints the mapping, so a 500 MB file never enters this process.
        if read_only && state.editor.is_none() {
            // Re-map on demand: a save drops the mapping (Windows will not write a mapped file),
            // so coming back to 只读 has to be able to build it again from the path.
            if state.mapped.is_none()
                && let Some(path) = path.as_deref()
                && let Ok(mapped) = crate::app::mapped::Mapped::open(path)
            {
                state.mapped = Some(std::sync::Arc::new(mapped));
            }
            if let Some(mapped) = state.mapped.clone() {
                state.editor = Some(Doc::from_mapped(mapped));
            }
        }
        // Read before the model borrows `state`: the modified mark compares against these.
        let (baseline, baseline_len) = (state.baseline, state.baseline_len);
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
        // The baseline recorded at load is the hash of the *window*; the model holds the whole
        // file, so on a big editable file the two never matched and undoing every edit left the
        // "未保存" mark on for good. Take it from the model once, while the tab is still clean.
        // Every file, not just a big one: the window of a CRLF file keeps its `\r` while the
        // rope folds it away, so the load-time hash never matched the model and undoing every edit
        // left "未保存" on for good — the complaint that kept coming back.
        if !state.baseline_from_model && !state.dirty {
            state.baseline = crate::text_hash(&doc_state.text());
            state.baseline_len = doc_state.len();
            state.baseline_from_model = true;
        }
        // The wrap index of a mapping is measured on its own thread: a 500 MB file needs four
        // million rows measured, and stepping 256 rows per frame took seconds of frames.
        if wrap_on
            && let Some(map) = state.wrap_cache.as_mut()
            && !map.is_complete()
        {
            if state.wrap_tail.is_none()
                && let Some(mapped) = doc_state.mapped_arc()
            {
                let (done, waiting) = std::sync::mpsc::channel();
                super::wrap_map::measure_mapping(
                    mapped,
                    map.usable(),
                    map.metrics(),
                    map.rows(),
                    map.measured(),
                    done,
                );
                state.wrap_tail = Some(waiting);
            }
            let mut batches = Vec::new();
            if let Some(waiting) = state.wrap_tail.as_ref() {
                while let Ok(batch) = waiting.try_recv() {
                    batches.push(batch);
                }
            }
            for (from, counts) in batches {
                map.push_counts(from, &counts);
            }
            if map.is_complete() {
                state.wrap_tail = None;
            }
        }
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
            // A worker fills the index for a mapping; the frame then never blocks on it.
            wrap_measured_elsewhere: state.wrap_tail.is_some(),
            followed: &mut state.followed_caret,
        };
        let outcome = view(ui, doc_state, index, settings);
        if outcome.changed || doc_state.take_changed() {
            // The model owns the text; comparing it with the window would copy every byte
            // (see the window/file table in docs/architecture.md).
            // Undoing every edit has to clear the mark. Comparing bytes is only worth it when
            // the length is back to the saved one — the only case where an undo could have
            // restored the original text.
            // `baseline_len` is the length of the *saved* text and must never follow the buffer:
            // updating it on every change made this comparison compare the buffer with itself,
            // so undoing every edit left the "未保存" mark on.
            // An undo the widget performed leaves the length back at the baseline; only then
            // is hashing the model worth it (a 150 MB file costs a fifth of a second).
            if state.recheck_dirty && doc_state.len() == baseline_len {
                state.dirty = crate::text_hash(&doc_state.text()) != baseline;
                state.recheck_dirty = false;
            }
            state.dirty = !(doc_state.len() == baseline_len
                && crate::text_hash(&doc_state.text()) == baseline);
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
        }
        if std::env::var_os("JUST_OPEN_TIMING").is_some() {
            eprintln!("[viewer] offset={:.1}", outcome.offset);
        }
        state.edit_offset = outcome.offset;
        state.x_offset = outcome.x_offset;
    }
}
