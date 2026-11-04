//! The editing window: only a slice of a big file is loaded, and saving
//! writes that slice back into place.

use crate::{
    App, CHUNK_BYTES, Data, Document, MAX_LOADED_BYTES, Source, TabState, WINDOW_BYTES, text_hash,
};

impl App {
    /// Write the loaded window back into its place in the file, leaving every byte
    /// outside the window untouched. Returns false when a full rewrite is the
    /// right thing (the whole file is loaded).
    pub(crate) fn splice_save(&mut self) -> bool {
        let Some(doc) = self.tabs.get(self.active) else {
            return false;
        };
        let Data::Text(data) = doc.data() else {
            return false;
        };
        let (offset, loaded, eof) = (data.offset as usize, data.loaded_size as usize, data.eof);
        let Source::Direct(path) = doc.source() else {
            return false;
        };
        if eof && offset == 0 {
            return false;
        }
        let path = path.clone();
        let window = data.text.clone();

        let Ok(old) = std::fs::read(&path) else {
            self.status = format!("无法读取 {} 以合并窗口", path.display());
            return true;
        };
        let merged = splice_window(&old, offset, loaded, window.as_bytes());

        // Write through a temporary file: a failed write must not truncate the
        // document.
        let temp = path.with_extension("just-open.tmp");
        if let Err(error) = std::fs::write(&temp, &merged) {
            self.status = format!("写入失败：{error}");
            return true;
        }
        if let Err(error) = std::fs::rename(&temp, &path) {
            self.status = format!("替换失败：{error}");
            return true;
        }

        // The window keeps its size in bytes, so the document's accounting holds.
        if let Some(state) = self.state.get_mut(self.active) {
            state.dirty = false;
            state.baseline = text_hash(&window);
            state.baseline_len = window.len();
        }
        self.hint = Some(format!("已保存窗口（{}–{} 字节）", offset, offset + window.len()));
        true
    }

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
        self.tabs[self.active] = fresh;
        let baseline = match self.tabs[self.active].data() {
            Data::Text(text) => (text_hash(&text.text), text.text.len()),
            _ => (0, 0),
        };
        let state = &mut self.state[self.active];
        *state = TabState {
            generation,
            baseline: baseline.0,
            baseline_len: baseline.1,
            edit_pending: true,
            render_pending: true,
            ..TabState::default()
        };
        self.render = None;
        self.hint = Some(format!(
            "窗口移至 {} 字节附近（大文件按窗口编辑，跳行/查找会自动移动窗口）",
            start
        ));
    }

    /// Append the next window when the reader reaches the end of what is loaded.
    pub(crate) fn maybe_extend(&mut self, index: usize, source: &Source) {
        let Some(doc) = self.tabs.get_mut(index) else { return };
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

/// Replace bytes `offset..offset+loaded` of `old` with `window`.
///
/// This is what makes windowed editing safe: everything outside the loaded window
/// is copied through byte for byte, and out-of-range offsets clamp instead of
/// panicking or truncating.
fn splice_window(old: &[u8], offset: usize, loaded: usize, window: &[u8]) -> Vec<u8> {
    let start = offset.min(old.len());
    let end = (offset.saturating_add(loaded)).min(old.len());
    let mut merged = Vec::with_capacity(old.len() + window.len());
    merged.extend_from_slice(&old[..start]);
    merged.extend_from_slice(window);
    merged.extend_from_slice(&old[end..]);
    merged
}

#[cfg(test)]
mod splice_tests {
    use super::splice_window;

    #[test]
    fn replaces_only_the_window() {
        let old = b"AAAABBBBCCCC";
        let merged = splice_window(old, 4, 4, b"bb");
        assert_eq!(merged, b"AAAAbbCCCC");
    }

    #[test]
    fn keeps_everything_outside_untouched() {
        let old = b"0123456789";
        let merged = splice_window(old, 0, 0, b"xyz");
        assert_eq!(merged, b"xyz0123456789");
    }

    #[test]
    fn clamps_offsets_past_the_end() {
        let old = b"12345";
        let merged = splice_window(old, 40, 100, b"9");
        assert_eq!(merged, b"123459");
    }
}
