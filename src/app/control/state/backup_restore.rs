//! Bringing unsaved text back into tabs after a restart or a crash.

use super::*;

impl App {
    /// Give a tab its unsaved text back, when a backup is newer than the file.
    pub(crate) fn restore_backup(&mut self, index: usize) {
        let Some(state) = self.state.get(index) else {
            return;
        };
        // A rendered page holds no text of its own, and a tab that never had a file has its
        // own way back.
        if state.file.binary == Some(true) || state.file.untitled || state.file.mapped.is_some() {
            return;
        }
        let Some(Source::Direct(path)) = self.tabs.get(index).map(|doc| doc.source()) else {
            return;
        };
        let path = path.clone();
        let key = Backup::key(&path);
        let Some(entry) = self.backup.take(&key, &path) else {
            return;
        };
        self.adopt(index, entry);
        // The adopted text is an unsaved edit again, so this session now keeps its backup until
        // the tab is saved, undone back to the file, or closed.
        self.backup.remember(&key);
        self.notice_info(i18n::tf(
            "notice-restored-backup",
            &[("path", Val::Str(path.display().to_string()))],
        ));
    }

    /// Tabs that never had a file: their text comes back as a tab of its own.
    pub(crate) fn restore_backups(&mut self) {
        let mut found: Vec<(String, Entry)> = Vec::new();
        // Snapshots written by the older, twenty-second mechanism: text nobody has seen since,
        // so it comes back as a tab rather than being dropped with the directory.
        found.extend(legacy_snapshots());
        // A missing directory is normal: nothing was ever unsaved on this machine.
        for path in self.backup.dir.clone().into_iter().flat_map(|dir| {
            std::fs::read_dir(dir)
                .into_iter()
                .flatten()
                .filter_map(Result::ok)
                .map(|entry| entry.path())
                .collect::<Vec<_>>()
        }) {
            if !path.extension().is_some_and(|extension| extension == "meta") {
                continue;
            }
            let Ok(meta) = std::fs::read_to_string(&path) else {
                continue;
            };
            let mut lines = meta.lines();
            if lines.next() != Some(UNTITLED) {
                // A file-backed backup waits for its file to be opened.
                continue;
            }
            let title = lines.next().map_or_else(|| i18n::t("tab-untitled"), str::to_owned);
            let caret = lines.next().and_then(|caret| caret.parse().ok()).unwrap_or(0);
            let Some(key) = path.file_stem().map(|stem| stem.to_string_lossy().into_owned()) else {
                continue;
            };
            let Some(body) = self.backup.path_of(&key, "txt") else {
                continue;
            };
            let Ok(text) = std::fs::read_to_string(body) else {
                continue;
            };
            found.push((key, Entry { text, caret, title }));
        }
        // Oldest first, so the tabs come back in the order they were written.
        found.sort_by(|left, right| left.0.cmp(&right.0));
        for (key, entry) in found {
            let Entry { text, caret, title } = entry;
            let mut doc = Document::untitled();
            if let Data::Text(window) = doc.data_mut() {
                window.text = text.clone();
                window.eof = true;
                window.rebuild_lines();
            }
            doc.rename_to(std::path::PathBuf::from(&title));
            let index = self.state.push_owned(doc, TabState::default());
            self.focus_tab(index);
            self.adopt(index, Entry { text, caret, title: String::new() });
            // The tab owns the text now: the copy on disk would restore it a second time.
            self.backup.clear(&key);
        }
        if self.tabs.len() > 1 {
            self.notice_info(i18n::tf(
                "notice-restored-buffers",
                &[("count", Val::Num(self.tabs.len() as f64))],
            ));
        }
    }

    /// Put one saved text into a tab, as an edit.
    fn adopt(&mut self, index: usize, entry: Entry) {
        let Some(state) = self.state.get_mut(index) else {
            return;
        };
        let mut doc = crate::app::doc::Doc::new(entry.text);
        let caret = entry.caret.min(doc.len());
        doc.move_caret(caret, false);
        state.edit.editor = Some(doc);
        state.edit.dirty = true;
        state.view.edit_pending = false;
        state.file.mode = Mode::Edit;
    }
}

/// What the old snapshot directory still holds, as one buffer per snapshot.
///
/// Its descriptions held a name, not a path, so the text cannot go back to a file: a tab is
/// the only honest place for it.
fn legacy_snapshots() -> Vec<(String, Entry)> {
    let Some(base) = crate::paths::cache() else {
        return Vec::new();
    };
    let dir = crate::paths::under(&base).join("recovery");
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        if !path.extension().is_some_and(|extension| extension == "txt") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let origin = std::fs::read_to_string(path.with_extension("meta")).unwrap_or_default();
        let origin = origin.trim();
        let title = if origin.is_empty() {
            i18n::t("tab-restored-buffer")
        } else {
            i18n::tf("tab-restored-origin", &[("origin", Val::Str(origin.to_owned()))])
        };
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(path.with_extension("meta"));
        out.push((path.to_string_lossy().into_owned(), Entry { text, caret: 0, title }));
    }
    let _ = std::fs::remove_dir(&dir);
    out
}
