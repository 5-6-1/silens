//! Tab lifecycle, persistence, and the external-change watcher.

use crate::i18n::{self, Val};
use crate::*;

impl App {
    pub(crate) fn close(&mut self, index: usize) {
        if index >= self.tabs.len() {
            return;
        }
        // Read the place before the tab goes: after the removal there is nothing left to ask.
        // A shell was never read, so it has no caret to remember — writing one here would move
        // the reader's place to the top of the file.
        if !self.state.get(index).is_some_and(|state| state.file.unread) {
            self.remember_place(index);
        }
        // Closed on purpose: the unsaved text is a decision the reader made, not a crash.
        self.forget_backup(index);
        self.tabs.remove(index);
        self.state.remove(index);
        self.active = self.active.min(self.tabs.len().saturating_sub(1));
        self.render = None;
        self.sync_settings_open();
        if self.tabs.is_empty() {
            self.settings.last_path = None;
        }
        self.persist();
    }

    pub(crate) fn any_dirty(&self) -> bool {
        self.state.iter().any(|state| state.edit.dirty)
    }

    /// Closing a tab that has unsaved edits asks before discarding them.
    pub(crate) fn request_close(&mut self, index: usize) {
        if self.state.get(index).is_some_and(|state| state.edit.dirty) {
            self.pending = Some(Pending::CloseTab(index));
            return;
        }
        self.close(index);
    }

    pub(crate) fn finish_pending(&mut self, pending: Pending, ctx: &egui::Context) {
        match pending {
            Pending::CloseTab(index) => self.close(index),
            Pending::Quit => {
                self.persist();
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    pub(crate) fn active_is_dir(&self) -> bool {
        self.tabs.get(self.active).is_some_and(|doc| doc.kind() == Kind::Container)
    }

    pub(crate) fn new_untitled(&mut self) {
        self.leave_settings();
        self.tabs.push(Document::untitled());
        let mut state = TabState::default();
        state.file.untitled = true;
        state.edit.dirty = true;
        self.state.push(state);
        self.active = self.tabs.len() - 1;
        let generation = self.next_gen;
        self.next_gen += 1;
        if let Some(state) = self.state.get_mut(self.active) {
            state.edit.generation = generation;
            state.edit.saved = Snapshot::of("", false);
            state.view.edit_pending = true;
            state.view.render_pending = true;
        }
        self.render = None;
        self.focus_editor = true;
        self.notice_info(i18n::t("tab-untitled"));
    }

    /// A new tab with no file behind it yet; saving asks where to put it.
    /// Mirror the live view preferences into the settings file.
    pub(crate) fn persist(&mut self) {
        self.remember_places();
        self.settings.sidebar_open = self.sidebar_open;
        self.settings.sidebar_width = self.sidebar_width;
        self.settings.session = self.session_lines();
        self.settings.typography = self.typography_lines();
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
            // Settings has its own draft-aware watcher; a plain reload here would discard drafts.
            if crate::configure::settings_config::owns(&path) {
                continue;
            }
            // A shell was never read; the first open reads the file, so there is no text to reload.
            if self.state.get(index).is_some_and(|state| state.file.unread) {
                continue;
            }
            let Ok(meta) = std::fs::metadata(&path) else {
                continue;
            };
            let Ok(modified) = meta.modified() else {
                continue;
            };
            let seen = self.state.get(index).map(|state| (state.file.mtime, state.file.disk_len));
            let seen = seen.and_then(|(at, len)| at.map(|at| (at, len)));
            if super::external::unchanged(seen, modified, meta.len()) {
                continue;
            }
            if self.state.get(index).is_some_and(|state| state.edit.dirty) {
                self.conflicts.insert(index);
                blocked += 1;
                continue;
            }
            if self.reload_tab(index, &path, modified) {
                reloaded += 1;
            }
        }

        if blocked > 0 {
            self.notice_info(i18n::tf(
                "notice-external-changed",
                &[("count", Val::Num(blocked as f64))],
            ));
        } else if reloaded > 0 {
            self.notice_info(i18n::tf(
                "notice-reloaded-external",
                &[("count", Val::Num(reloaded as f64))],
            ));
        }
    }

    pub(crate) fn reload_tab(
        &mut self, index: usize, path: &std::path::Path, modified: std::time::SystemTime,
    ) -> bool {
        self.reload_tab_as(index, path, modified, None)
    }

    /// Rebuild a tab from its file, decoding with `forced` when the reader named an encoding.
    ///
    /// Everything else is the same load: the baseline snapshot, the generation and the pending
    /// flags are what make a reload indistinguishable from a fresh open.
    pub(crate) fn reload_tab_as(
        &mut self, index: usize, path: &std::path::Path, modified: std::time::SystemTime,
        forced: Option<&'static str>,
    ) -> bool {
        let Ok(mut doc) = Document::open(path) else {
            return false;
        };
        if doc.load_text_window_as(0, app::files_window::first_window_bytes(), forced).is_err() {
            return false;
        }
        let (baseline, crlf) = match doc.data() {
            Data::Text(text) => ((text_hash(&text.text), text.text.len()), text.crlf),
            _ => ((0, 0), false),
        };
        let generation = self.next_gen;
        self.next_gen += 1;
        self.tabs[index] = doc;
        let state = &mut self.state[index];
        *state = TabState {
            edit: TabEdit {
                generation,
                saved: Snapshot { hash: baseline.0, len: baseline.1, crlf },
                ..TabEdit::default()
            },
            file: TabFile {
                mtime: Some(modified),
                // The size too, or the next pass calls the fresh reload a change again.
                disk_len: std::fs::metadata(path).map_or(0, |meta| meta.len()),
                ..TabFile::default()
            },
            view: TabView { edit_pending: true, render_pending: true, ..TabView::default() },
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
        let needs = self.state.get(index).is_some_and(|state| state.edit.editor.is_none());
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
            state.edit.editor = Some(loaded);
        }
    }
}
impl App {
    /// The byte where a 1-based line starts, from the model, with the model's line count.
    pub(crate) fn line_byte(&self, line: usize) -> Option<(usize, usize)> {
        let doc = self.state.get(self.active)?.edit.editor.as_ref()?;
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
    /// Drop matches inside a bigger word; the rule is the caret's own word rule.
    pub(crate) fn whole_word_hits(&self, hits: Vec<(usize, usize)>) -> Vec<(usize, usize)> {
        let Some(doc) = self.state.get(self.active).and_then(|state| state.edit.editor.as_ref())
        else {
            return hits;
        };
        hits.into_iter()
            .filter(|(start, end)| {
                let before =
                    *start > 0 && crate::app::find_scan::is_word(&doc.bytes_in(start - 1, *start));
                let after = crate::app::find_scan::is_word(&doc.bytes_in(*end, end + 1));
                !before && !after
            })
            .collect()
    }

    /// One place a search is run.
    pub(crate) fn search_matches(&mut self) -> Vec<(usize, usize)> {
        let Some(doc) = self.tabs.get(self.active) else {
            return Vec::new();
        };
        // A regex is matched over a prefix: the engine needs the slice to span a window edge.
        if self.find.regex {
            let budget = if self.find.deep { usize::MAX } else { 32 * 1024 * 1024 };
            let doc = self.state.get(self.active).and_then(|state| state.edit.editor.as_ref());
            let Some(doc) = doc else {
                return Vec::new();
            };
            return match super::find_regex::matches(doc, &self.find.query, self.find.case, budget) {
                Ok(search) => {
                    // Say it once, in the one notice channel: a prefix search that stays silent
                    // reads as "no matches past here".
                    if !search.whole {
                        self.notice_info(i18n::tf(
                            "find-regex-partial",
                            &[("mb", Val::Num((budget / (1024 * 1024)) as f64))],
                        ));
                    }
                    search.hits
                }
                Err(error) => {
                    self.notice_info(i18n::tf(
                        "notice-bad-regex",
                        &[("error", Val::Str(error.to_string()))],
                    ));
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
            .and_then(|state| state.edit.editor.as_ref())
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
        // The rope is searched here, not the file on disk: loading a CRLF file normalises its
        // line endings, so a scan over the raw bytes reports every match one byte late per line
        // and the bands land beside the words they belong to. A mapping is the file, so it is
        // still scanned as bytes above.
        if let Some(doc) = self.state.get(self.active).and_then(|state| state.edit.editor.as_ref())
        {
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
