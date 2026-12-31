//! Loaded windows for plain-text tabs: a view extends its text chunk by chunk as the reader
//! reaches the end, while editing keeps one fixed-size window and re-centres it when the target
//! byte is outside. `SILENS_FORCE_MODE` pins the side.

use crate::i18n::{self, Val};
use crate::{
    App, CHUNK_BYTES, Data, Document, MAX_LOADED_BYTES, Mode, Source, TabState, WINDOW_BYTES,
    text_hash,
};

impl App {
    /// Make sure `byte` is inside the loaded window, reloading around it when it is
    /// not. Editing keeps one fixed-size window, so this is how goto/search reach
    /// the rest of a large file.
    pub(crate) fn ensure_byte_in_window(&mut self, byte: u64) {
        let Some(doc) = self.tabs.get(self.active) else {
            return;
        };
        let Data::Text(text) = doc.data() else {
            return;
        };
        let (offset, loaded, eof) = (text.offset, text.loaded_size, text.eof);
        if eof && offset == 0 {
            return;
        }
        if byte >= offset && byte < offset + loaded {
            return;
        }
        let Source::Direct(path) = doc.source() else {
            return;
        };
        let path = path.clone();
        // Centre the new window on the target, aligned to a line boundary.
        let half = (WINDOW_BYTES / 2) as u64;
        let start = byte.saturating_sub(half);
        let Ok(mut fresh) = Document::open(&path) else {
            return;
        };
        if fresh.load_text_window(start, WINDOW_BYTES).is_err() {
            return;
        }
        // Align: drop the partial first line so the window starts clean.
        if let Data::Text(data) = fresh.data_mut()
            && let Some(first_newline) = data.text.find('\n')
            && first_newline + 1 < data.text.len()
        {
            let drop = first_newline + 1;
            data.text.replace_range(0..drop, "");
            data.offset += drop as u64;
            data.loaded_size = data.text.len() as u64;
            data.rebuild_lines();
        }
        let generation = self.next_gen;
        self.next_gen += 1;
        let active = self.active;
        self.state.tabs[active] = fresh;
        let (baseline, crlf) = match self.state.tabs[active].data() {
            Data::Text(text) => ((text_hash(&text.text), text.text.len()), text.crlf),
            _ => ((0, 0), false),
        };
        let state = &mut self.state[active];
        *state = TabState {
            edit: crate::TabEdit {
                generation,
                saved: crate::Snapshot { hash: baseline.0, len: baseline.1, crlf },
                ..crate::TabEdit::default()
            },
            view: crate::TabView {
                edit_pending: true,
                render_pending: true,
                ..crate::TabView::default()
            },
            ..TabState::default()
        };
        self.notice_info(i18n::tf("window-moved", &[("byte", Val::Num(start as f64))]));
    }

    /// Append the next window when the reader reaches the end of what is loaded.
    pub(crate) fn maybe_extend(&mut self, index: usize, source: &Source) {
        let Some(doc) = self.state.tabs.get_mut(index) else { return };
        let Data::Text(text) = doc.data_mut() else { return };
        if text.eof || text.loaded_size >= MAX_LOADED_BYTES {
            return;
        }
        if self.last_extend.is_some_and(|(last_index, last_loaded)| {
            last_index == index && last_loaded >= text.loaded_size
        }) {
            return;
        }
        if text.extend(source, CHUNK_BYTES).unwrap_or(false) {
            self.last_extend = Some((index, text.loaded_size));
        }
    }
}

impl App {
    /// `SILENS_FORCE_MODE=view|edit` pins the side for probes and pixel comparisons.
    ///
    /// Normally the mode follows the file: a huge file opens as a readable view, everything
    /// else opens on the editing side. A comparison between the two sides needs both runs
    /// to show the same file the same way, so the probe overrides it.
    pub(crate) fn force_mode(&mut self) {
        let Ok(mode) = std::env::var("SILENS_FORCE_MODE") else {
            return;
        };
        self.mode = match mode.to_ascii_lowercase().as_str() {
            "view" => Mode::View,
            "edit" => Mode::Edit,
            _ => self.mode,
        };
    }
}
