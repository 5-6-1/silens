//! Unsaved text, kept where a crash cannot reach it.
//!
//! The model of an edited tab lives in memory only. A crash, a driver reset, or the power going
//! away takes it with it, and the reader is left guessing how much of their work the last save
//! captured. So a dirty tab writes its text every few seconds beside its identity under
//! `%APPDATA%\silens\backup`, and the next time that file is opened the backup comes back
//! marked dirty, at the caret it was left at.
//!
//! Three rules keep this from turning into a log of everything. A backup is deleted the moment
//! the file is written (the text on disk is then the newer one), a tab closed on purpose takes
//! its backup with it, and a document too large to write without a stall is skipped rather than
//! copied every few seconds.
//!
//! A tab that has never been saved has no file to hang a backup on: its text is kept under a
//! name of its own and comes back as a tab, because there is nowhere else for it to go.

use crate::i18n::{self, Val};
use crate::*;

/// How often a dirty tab is written back.
const INTERVAL: std::time::Duration = std::time::Duration::from_secs(5);

/// A document larger than this is not worth a backup write every few seconds.
const MAX_BYTES: usize = 16 * 1024 * 1024;

/// The first line of a description of a buffer that has no file.
const UNTITLED: &str = "untitled";

/// One saved text, as read back.
pub(crate) struct Entry {
    pub(crate) text: String,
    pub(crate) caret: usize,
    /// The title of a buffer with no file; empty for a file-backed tab.
    pub(crate) title: String,
}

/// The backup directory and when it was last written to.
pub(crate) struct Backup {
    dir: Option<std::path::PathBuf>,
    last: std::time::Instant,
}

impl Default for Backup {
    fn default() -> Self {
        Self {
            dir: crate::settings::path()
                .and_then(|path| path.parent().map(|dir| dir.join("backup"))),
            last: std::time::Instant::now(),
        }
    }
}

impl Backup {
    /// A file name that stays with the file even when it moves through another directory.
    fn key(path: &std::path::Path) -> String {
        format!("{:016x}", crate::text_hash(&path.to_string_lossy()))
    }

    /// True once per interval, so the walk over the tabs costs nothing in between.
    fn due(&mut self, force: bool) -> bool {
        if !force && self.last.elapsed() < INTERVAL {
            return false;
        }
        self.last = std::time::Instant::now();
        true
    }

    fn path_of(&self, key: &str, extension: &str) -> Option<std::path::PathBuf> {
        Some(self.dir.as_ref()?.join(format!("{key}.{extension}")))
    }

    /// Write one text and where its caret was.
    ///
    /// The body is written first and the description second: a body without a description is
    /// ignored on the way back, which is what a half-written backup has to look like.
    fn write(&self, key: &str, head: &str, text: &str, caret: usize) -> std::io::Result<()> {
        let Some(dir) = self.dir.as_ref() else {
            return Ok(());
        };
        std::fs::create_dir_all(dir)?;
        std::fs::write(self.path_of(key, "txt").expect("a directory"), text)?;
        let head = format!("{head}\n{caret}\n{}\n", clock_now());
        std::fs::write(self.path_of(key, "meta").expect("a directory"), head)
    }

    /// The backup for a file, if there is one that still belongs to it.
    fn take(&self, key: &str, path: &std::path::Path) -> Option<Entry> {
        let meta = std::fs::read_to_string(self.path_of(key, "meta")?).ok()?;
        let mut lines = meta.lines();
        // A hash collision would hand one file another file's text: the path decides.
        if lines.next()? != path.display().to_string() {
            return None;
        }
        let caret = lines.next()?.parse().ok()?;
        let text = std::fs::read_to_string(self.path_of(key, "txt")?).ok()?;
        // A backup that says exactly what the file already says is nothing to recover. It used
        // to come back as a "未保存" tab all the same — the reader pressed nothing, and the file
        // was not changed, so the only thing the recovery produced was a doubt about the file.
        if std::fs::read_to_string(path).is_ok_and(|on_disk| on_disk == text) {
            self.clear(key);
            return None;
        }
        Some(Entry { text, caret, title: String::new() })
    }

    fn clear(&self, key: &str) {
        for extension in ["txt", "meta"] {
            if let Some(path) = self.path_of(key, extension) {
                let _ = std::fs::remove_file(path);
            }
        }
    }
}

impl App {
    /// Write every dirty tab that is small enough to write without a stall.
    ///
    /// A window with nothing to do asks for no frames at all, so the clock has to be asked for
    /// explicitly: without the `request_repaint_after` below, the backup was written once by the
    /// frame that followed the edit and never again, and the next few minutes of typing would
    /// have been lost exactly the way the backup exists to prevent.
    pub(crate) fn backup_dirty(&mut self, ctx: &egui::Context) {
        if self.state.iter().any(|state| state.edit.dirty) {
            ctx.request_repaint_after(INTERVAL);
        }
        self.backup_now(false);
    }

    /// The same, with the throttle lifted: quitting is the last chance to keep an edit.
    pub(crate) fn backup_force(&mut self) {
        self.backup_now(true);
    }

    fn backup_now(&mut self, force: bool) {
        if !self.backup.due(force) {
            return;
        }
        for index in 0..self.tabs.len() {
            let Some(state) = self.state.get(index) else {
                continue;
            };
            if !state.edit.dirty || state.file.binary == Some(true) {
                continue;
            }
            // Never read means never edited: a shell has nothing to write down.
            if state.file.unread {
                continue;
            }
            let untitled = state.file.untitled;
            let Some(doc) = state.edit.editor.as_ref() else {
                continue;
            };
            if doc.len() > MAX_BYTES {
                continue;
            }
            let text = doc.text();
            let caret = doc.caret();
            match self.tabs[index].source() {
                Source::Direct(path) if !untitled => {
                    let path = path.clone();
                    let key = Backup::key(&path);
                    let _ = self.backup.write(&key, &path.display().to_string(), &text, caret);
                }
                // Nowhere else to put it: the tab's own name is the identity.
                _ => {
                    let name = self.tabs[index].name();
                    let key = format!("{:016x}", crate::text_hash(name));
                    let _ = self.backup.write(&key, &format!("{UNTITLED}\n{name}"), &text, caret);
                }
            }
        }
    }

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
        let Some(entry) = self.backup.take(&Backup::key(&path), &path) else {
            return;
        };
        self.adopt(index, entry);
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
            self.tabs.push(doc);
            self.state.push(TabState::default());
            let index = self.tabs.len() - 1;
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

    /// Drop the backup of one tab, because its text is on disk or its tab is gone.
    pub(crate) fn forget_backup(&self, index: usize) {
        let Some(doc) = self.tabs.get(index) else {
            return;
        };
        let untitled = self.state.get(index).is_some_and(|state| state.file.untitled);
        match doc.source() {
            Source::Direct(path) if !untitled => self.backup.clear(&Backup::key(path)),
            _ => self.backup.clear(&format!("{:016x}", crate::text_hash(doc.name()))),
        }
    }

    /// Point one test's crash copies at a directory of its own.
    #[cfg(test)]
    pub(crate) fn set_backup_dir(&mut self, dir: std::path::PathBuf) {
        self.backup.dir = Some(dir);
    }
}

/// A clock reading a person can read, without a date-time crate.
fn clock_now() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    let seconds = now % 86_400;
    format!("{:02}:{:02}:{:02}", seconds / 3_600, (seconds % 3_600) / 60, seconds % 60)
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

#[cfg(test)]
#[path = "backup_tests.rs"]
mod tests;
