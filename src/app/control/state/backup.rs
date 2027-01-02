//! Unsaved text, kept where a crash cannot reach it.
//!
//! The model of an edited tab lives in memory only. A crash, a driver reset, or the power going
//! away takes it with it, and the reader is left guessing how much of their work the last save
//! captured. So a dirty tab writes its text every few seconds beside its identity under
//! `%APPDATA%\silens\backup`, and the next time that file is opened the backup comes back
//! marked dirty, at the caret it was left at.
//!
//! Four rules keep this from turning into a log of everything. A backup is deleted the moment
//! the file is written (the text on disk is then the newer one), a tab closed on purpose takes
//! its backup with it, a tab that is no longer unsaved — undone back to the saved text, or
//! closed while clean — loses its backup on the next pass, and a document too large to write
//! without a stall is skipped rather than copied every few seconds.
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
    /// Keys this session wrote or adopted: the only backups it may sweep away.
    written: std::sync::Mutex<std::collections::HashSet<String>>,
}

impl Default for Backup {
    fn default() -> Self {
        Self {
            dir: crate::settings::path()
                .and_then(|path| path.parent().map(|dir| dir.join("backup"))),
            last: std::time::Instant::now(),
            written: Default::default(),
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
        std::fs::write(self.path_of(key, "meta").expect("a directory"), head)?;
        self.remember(key);
        Ok(())
    }

    fn remember(&self, key: &str) {
        self.written.lock().unwrap_or_else(|poison| poison.into_inner()).insert(key.to_owned());
    }

    /// The keys this session has a live copy for.
    fn held(&self) -> Vec<String> {
        self.written.lock().unwrap_or_else(|poison| poison.into_inner()).iter().cloned().collect()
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
        self.written.lock().unwrap_or_else(|poison| poison.into_inner()).remove(key);
    }
}

impl App {
    /// Write every dirty tab that is small enough to write without a stall.
    ///
    /// A window with nothing to do asks for no frames at all, so the clock has to be asked for
    /// explicitly: without the `request_repaint_after` below, the backup was written once by the
    /// frame that followed the edit and never again, and the next few minutes of typing would
    /// have been lost exactly the way the backup exists to prevent.
    pub(crate) fn backup_dirty(&mut self, shell: &dyn crate::app::shell_port::ShellPort) {
        if self.state.iter().any(|state| state.edit.dirty) {
            shell.request_repaint_after(INTERVAL);
        }
        self.backup_now(false);
    }

    /// The same, with the throttle lifted: quitting is the last chance to keep an edit.
    pub(crate) fn backup_force(&mut self) {
        self.backup_now(true);
    }

    fn backup_now(&mut self, force: bool) {
        // Even a frame that writes nothing notices a tab that stopped being unsaved.
        self.sweep_backups();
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

    /// The backup key a tab writes under: its file when it has one, its own name otherwise.
    fn backup_key(&self, index: usize) -> Option<String> {
        let doc = self.tabs.get(index)?;
        let untitled = self.state.get(index).is_some_and(|state| state.file.untitled);
        Some(match doc.source() {
            Source::Direct(path) if !untitled => Backup::key(path),
            _ => format!("{:016x}", crate::text_hash(doc.name())),
        })
    }

    /// Drop every backup this session holds that no unsaved tab owns any more: a tab undone
    /// back to its saved text, closed while clean, or saved under another identity.
    fn sweep_backups(&self) {
        let held = self.backup.held();
        if held.is_empty() {
            return;
        }
        let owned: Vec<String> = (0..self.tabs.len())
            .filter(|&index| {
                self.state.get(index).is_some_and(|state| {
                    state.edit.dirty
                        && state.file.binary != Some(true)
                        && !state.file.unread
                        && state.edit.editor.is_some()
                })
            })
            .filter_map(|index| self.backup_key(index))
            .collect();
        for key in held {
            if !owned.contains(&key) {
                self.backup.clear(&key);
            }
        }
    }

    /// Drop the backup of one tab, because its text is on disk or its tab is gone.
    pub(crate) fn forget_backup(&self, index: usize) {
        if let Some(key) = self.backup_key(index) {
            self.backup.clear(&key);
        }
        // A saved tab also drops copies its earlier identities left behind (untitled → saved).
        self.sweep_backups();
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

#[path = "backup_restore.rs"]
mod restore;
#[cfg(test)]
#[path = "backup_tests.rs"]
mod tests;
