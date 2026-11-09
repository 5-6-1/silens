//! Tab lifecycle, persistence, and the external-change watcher.

use crate::*;

impl App {
    pub(crate) fn close(&mut self, index: usize) {
        if index >= self.tabs.len() {
            return;
        }
        self.tabs.remove(index);
        self.state.remove(index);
        self.active = self.active.min(self.tabs.len().saturating_sub(1));
        self.render = None;
    }

    pub(crate) fn any_dirty(&self) -> bool {
        self.state.iter().any(|state| state.dirty)
    }

    /// Closing a tab that has unsaved edits asks before discarding them.
    pub(crate) fn request_close(&mut self, index: usize) {
        if self.state.get(index).is_some_and(|state| state.dirty) {
            self.pending = Some(Pending::CloseTab(index));
            return;
        }
        self.close(index);
    }

    pub(crate) fn finish_pending(&mut self, pending: Pending, ctx: &egui::Context) {
        match pending {
            Pending::CloseTab(index) => self.close(index),
            Pending::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
        }
    }

    pub(crate) fn next_tab(&mut self) {
        if !self.tabs.is_empty() {
            self.active = (self.active + 1) % self.tabs.len();
            self.render = None;
        }
    }

    pub(crate) fn active_is_dir(&self) -> bool {
        self.tabs.get(self.active).is_some_and(|doc| doc.kind() == Kind::Container)
    }

    pub(crate) fn open_selected(&mut self) {
        let target = {
            let Some(doc) = self.tabs.get(self.active) else {
                return;
            };
            let Data::Container(container) = doc.data() else {
                return;
            };
            let Some(member) = container.members.get(self.state[self.active].cursor) else {
                return;
            };
            let Source::Direct(dir) = doc.source() else {
                return;
            };
            dir.join(&member.name)
        };
        self.open(target);
    }

    pub(crate) fn new_untitled(&mut self) {
        self.tabs.push(Document::untitled());
        let state = TabState { untitled: true, dirty: true, ..TabState::default() };
        self.state.push(state);
        self.active = self.tabs.len() - 1;
        let generation = self.next_gen;
        self.next_gen += 1;
        if let Some(state) = self.state.get_mut(self.active) {
            state.generation = generation;
            state.baseline = text_hash("");
            state.edit_pending = true;
            state.render_pending = true;
        }
        self.render = None;
        self.focus_editor = true;
        self.status = "未命名".to_owned();
    }

    /// A new tab with no file behind it yet; saving asks where to put it.
    /// Mirror the live view preferences into the settings file.
    pub(crate) fn persist(&mut self) {
        self.settings.font_size = self.font_size;
        self.settings.wrap = self.wrap;
        self.settings.sidebar_open = self.sidebar_open;
        self.settings.sidebar_width = self.sidebar_width;
        self.settings.session = self.session_lines();
        self.settings.typography = self.typography_lines();
        self.settings.font_file = self.font_file.clone();
        self.settings.save();
    }

    pub(crate) fn watch_external_changes(&mut self) {
        let now = std::time::Instant::now();
        if let Some(last) = self.last_watch
            && now.duration_since(last).as_millis() < 500
        {
            return;
        }
        self.last_watch = Some(now);

        let mut reloaded = 0;
        let mut blocked = 0;
        for index in 0..self.tabs.len() {
            let Some(doc) = self.tabs.get(index) else {
                continue;
            };
            let Source::Direct(path) = doc.source() else {
                continue;
            };
            let path = path.clone();
            let Ok(meta) = std::fs::metadata(&path) else {
                continue;
            };
            let Ok(modified) = meta.modified() else {
                continue;
            };
            let seen = self.state.get(index).and_then(|state| state.mtime);
            if seen.is_some_and(|seen| modified <= seen) {
                continue;
            }
            if self.state.get(index).is_some_and(|state| state.dirty) {
                self.conflicts.insert(index);
                blocked += 1;
                continue;
            }
            if self.reload_tab(index, &path, modified) {
                reloaded += 1;
            }
        }

        if blocked > 0 {
            self.hint = Some(format!("{blocked} 个标签在磁盘上被修改；保存会覆盖外部改动"));
        } else if reloaded > 0 {
            self.hint = Some(format!("已重新载入 {reloaded} 个被外部修改的文件"));
        }
    }

    pub(crate) fn reload_tab(
        &mut self, index: usize, path: &std::path::Path, modified: std::time::SystemTime,
    ) -> bool {
        let Ok(mut doc) = Document::open(path) else {
            return false;
        };
        if doc.load_text_window(0, app::files::first_window_bytes()).is_err() {
            return false;
        }
        let baseline = match doc.data() {
            Data::Text(text) => (text_hash(&text.text), text.text.len()),
            _ => (0, 0),
        };
        let generation = self.next_gen;
        self.next_gen += 1;
        self.tabs[index] = doc;
        let state = &mut self.state[index];
        *state = TabState {
            generation,
            baseline: baseline.0,
            baseline_len: baseline.1,
            mtime: Some(modified),
            edit_pending: true,
            render_pending: true,
            ..TabState::default()
        };
        self.render = None;
        true
    }

    /// Build the whole-document model when a search needs it.
    ///
    /// Searching used to fall back to the loaded 64 KB window whenever the viewer had not
    /// built a model yet — which is why a match beyond ~20 000 lines was never found.
    pub(crate) fn ensure_model(&mut self) {
        let index = self.active;
        let needs = self.state.get(index).is_some_and(|state| state.editor.is_none());
        if !needs {
            return;
        }
        let Some(doc) = self.tabs.get(index) else {
            return;
        };
        // Every document is roped now, so this only asks "is there a file to load".
        let big = true;
        let path = match doc.source() {
            Source::Direct(_) if big => Some(doc.source().clone()),
            _ => None,
        };
        let Some(Source::Direct(path)) = path else {
            return;
        };
        let Ok(loaded) = super::doc::Doc::load(&path) else {
            return;
        };
        if let Some(state) = self.state.get_mut(index) {
            state.editor = Some(loaded);
        }
    }
}
impl App {
    /// The byte where a 1-based line starts, from the model, with the model's line count.
    pub(crate) fn line_byte(&self, line: usize) -> Option<(usize, usize)> {
        let doc = self.state.get(self.active)?.editor.as_ref()?;
        let rows = doc.line_count();
        let row = line.saturating_sub(1).min(rows.saturating_sub(1));
        Some((doc.index_of(row, 0), rows))
    }

    /// The same line, from the loaded window, for a side that has no model yet.
    pub(crate) fn window_byte(&self, line: usize) -> Option<usize> {
        let doc = self.tabs.get(self.active)?;
        let Data::Text(text) = doc.data() else {
            return None;
        };
        text.line_starts.get(line.saturating_sub(1)).copied()
    }
}
impl App {
    /// Drop matches that sit inside a bigger word.
    ///
    /// The rule is the caret's own word rule: letters, digits, underscore, and anything outside
    /// ASCII (CJK text has no spaces to lean on).
    pub(crate) fn whole_word_hits(&self, hits: Vec<(usize, usize)>) -> Vec<(usize, usize)> {
        let Some(doc) = self.state.get(self.active).and_then(|state| state.editor.as_ref()) else {
            return hits;
        };
        hits.into_iter()
            .filter(|(start, end)| {
                let before = *start > 0 && is_word(&doc.bytes_in(start - 1, *start));
                let after = is_word(&doc.bytes_in(*end, end + 1));
                !before && !after
            })
            .collect()
    }

    /// The one place a search is actually run.
    pub(crate) fn search_matches(&mut self) -> Vec<(usize, usize)> {
        let Some(doc) = self.tabs.get(self.active) else {
            return Vec::new();
        };
        // A regular expression is matched over a prefix, not streamed: the engine needs the
        // whole slice for a match that spans a window edge, and a compiled pattern over the
        // budget costs a few tens of milliseconds — inside the debounce.
        if self.find.regex {
            let budget = if self.find.deep { usize::MAX } else { 32 * 1024 * 1024 };
            let doc = self.state.get(self.active).and_then(|state| state.editor.as_ref());
            let Some(doc) = doc else {
                return Vec::new();
            };
            return match super::find_regex::matches(doc, &self.find.query, self.find.case, budget) {
                Ok(hits) => hits,
                Err(error) => {
                    self.hint = Some(format!("正则无效：{error}"));
                    Vec::new()
                }
            };
        }
        if self.find.query.is_empty() {
            return Vec::new();
        }
        // The viewer may hold the whole file (roped); search that, not just the
        // loaded window.
        // A mapped file is scanned by a worker: 500 MB takes ~2 s, which cannot happen in a frame.
        if let Some(mapped) = self
            .state
            .get(self.active)
            .and_then(|state| state.editor.as_ref())
            .and_then(|doc| doc.mapped_arc())
        {
            let query = self.find.query.clone();
            let case = self.find.case;
            let stale =
                self.find.scan.as_ref().is_none_or(|scan| !scan.matches_query(&query, case));
            if stale {
                self.find.scan = Some(super::find_scan::Scan::start(mapped, &query, case));
            }
            if let Some(scan) = self.find.scan.as_mut() {
                scan.drain();
                return scan.hits().to_vec();
            }
        }
        // A buffer with no unsaved changes *is* the file on disk, so the search can read the same
        // bytes the read-only side scans: ~1 GB/s instead of ~130 MB/s, streamed off the frame.
        // Once the reader edits, bytes and buffer diverge and the rope is searched instead.
        let dirty = self.state.get(self.active).is_some_and(|state| state.dirty);
        let path = match self.tabs.get(self.active).map(|doc| doc.source().clone()) {
            Some(Source::Direct(path)) if !dirty => Some(path),
            _ => None,
        };
        if let Some(path) = path
            && let Ok(bytes) = super::mapped::Mapped::open_bytes(&path)
        {
            let query = self.find.query.clone();
            let case = self.find.case;
            let stale =
                self.find.scan.as_ref().is_none_or(|scan| !scan.matches_query(&query, case));
            if stale {
                self.find.scan = Some(super::find_scan::Scan::start(bytes, &query, case));
            }
            if let Some(scan) = self.find.scan.as_mut() {
                scan.drain();
                return scan.hits().to_vec();
            }
        }
        if let Some(doc) = self.state.get(self.active).and_then(|state| state.editor.as_ref()) {
            // A rope cannot be handed to a worker, so the search steps through it: one window
            // per frame, hits appearing as they are found. The old prefix budget is gone — an
            // editable file could only find its first 64 MB, and the reason was "a full walk
            // would freeze the frame", which stepping removes instead of tolerating.
            let query = self.find.query.clone();
            let case = self.find.case;
            let total = doc.len();
            let stale =
                self.find.stepped.as_ref().is_none_or(|step| {
                    !step.matches_query(&query, case) || step.progress().1 != total
                });
            if stale {
                self.find.stepped = Some(super::find_scan::Stepped::start(&query, case, total));
            }
            if let Some(step) = self.find.stepped.as_mut() {
                if !step.is_done() {
                    step.step(doc, 8 * 1024 * 1024);
                }
                return step.hits().to_vec();
            }
        }
        let Data::Text(text) = doc.data() else {
            return Vec::new();
        };
        CONFIGURES[self.resolved_config()].search(&text.text, &self.find.query, self.find.case)
    }
}

/// Whether the first character of `text` makes a match part of a longer word.
fn is_word(text: &str) -> bool {
    text.chars().next().is_some_and(|c| c.is_alphanumeric() || c == '_')
}
#[cfg(test)]
mod word_tests {
    use super::is_word;

    #[test]
    fn a_word_character_is_what_double_click_would_take() {
        assert!(is_word("a"));
        assert!(is_word("7"));
        assert!(is_word("_"));
        assert!(is_word("中"), "CJK has no spaces to lean on");
        assert!(!is_word(" "));
        assert!(!is_word("."));
        assert!(!is_word(""), "the end of the document is not a word");
    }
}
