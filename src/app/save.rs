//! Writing a tab back to disk: the one place a document becomes a file.

use crate::*;

impl App {
    pub(crate) fn save(&mut self) {
        if self.state.get(self.active).is_some_and(|state| state.file.untitled) {
            self.save_as();
            return;
        }
        // The model holds the whole file, so its text *is* the file. Splicing the loaded
        // window here would write 64 KB and drop every edit outside it.
        // Warn once: a file changed under a dirty tab is a choice, and overwriting it on the
        // first Ctrl+S takes that choice away. The second save proceeds.
        if std::env::var_os("JUST_OPEN_SAVE_TRACE").is_some() {
            eprintln!(
                "[save] conflict={} active={}",
                self.conflicts.contains(&self.active),
                self.active
            );
        }
        if self.conflicts.remove(&self.active) {
            self.notice_info("文件在磁盘上被修改过；再按一次保存将覆盖外部改动".to_owned());
            return;
        }
        let Some((path, text)) = self.active_text() else {
            return;
        };
        // The file's own line endings are restored on the way out; the snapshot holds the model.
        let line_ending_expanded = matches!(
            self.tabs.get(self.active).map(|doc| doc.data()),
            Some(Data::Text(window)) if window.crlf
        );
        let baseline = text_hash(&text);
        let length = text.len();
        let written = super::status::convert_line_endings(&text, line_ending_expanded);
        // Windows refuses to write a file this process has mapped (os error 1224). A tab keeps
        // its mapping so a configuration switch can hand it back; for the write it has to go.
        if let Some(state) = self.state.get_mut(self.active) {
            state.file.mapped = None;
        }
        match std::fs::write(&path, written.as_bytes()) {
            Ok(()) => {
                self.notice_info(format!("已保存 {}", path.display()));
                if let Some(state) = self.state.get_mut(self.active) {
                    state.edit.dirty = false;
                    state.edit.saved =
                        crate::Snapshot { hash: baseline, len: length, crlf: line_ending_expanded };
                    // The file we just wrote is the file on disk. Without this the watcher
                    // read our own save as an external change and reloaded the tab, which
                    // threw the caret and the scroll position back to the top of the file.
                    if let Ok(meta) = std::fs::metadata(&path) {
                        state.file.mtime = meta.modified().ok();
                        state.file.disk_len = meta.len();
                    }
                }
                self.conflicts.remove(&self.active);
                // The text is on disk now: the copy kept for a crash is the older one.
                self.forget_backup(self.active);
            }
            Err(error) => {
                // A hint, not just `status`: a failed save that only touches the status line is
                // invisible next to the position, and the `--cmd` answer said "ok saved".
                self.notice_info(format!("保存失败：{error}"));
                self.notice_error(format!("保存失败：{error}"));
            }
        }
    }

    pub(crate) fn save_as(&mut self) {
        let Some((path, text)) = self.active_text() else {
            return;
        };
        let name = if self.state.get(self.active).is_some_and(|state| state.file.untitled) {
            // Untitled tabs default to the bare name; the extension is the user's choice.
            "未命名".to_owned()
        } else {
            path.file_name().map_or_else(
                || "untitled.txt".to_owned(),
                |name| name.to_string_lossy().into_owned(),
            )
        };
        let Some(target) = rfd::FileDialog::new().set_file_name(name).save_file() else {
            return;
        };
        match std::fs::write(&target, text.as_bytes()) {
            Ok(()) => {
                // An untitled tab adopts the chosen file from now on.
                if self.state.get(self.active).is_some_and(|state| state.file.untitled) {
                    if let Ok(mut doc) = Document::open(&target)
                        && doc
                            .load_text_window(0, super::files_window::first_window_bytes())
                            .is_ok()
                    {
                        self.tabs[self.active] = doc;
                        if let Some(state) = self.state.get_mut(self.active) {
                            state.file.untitled = false;
                            state.edit.dirty = false;
                        }
                    }
                } else if let Some(state) = self.state.get_mut(self.active) {
                    state.edit.dirty = false;
                }
                // The text has a file now; the crash copy it used to need is in the way.
                self.forget_backup(self.active);
                self.notice_info(format!("已保存 {}", target.display()));
            }
            Err(error) => self.notice_error(format!("另存失败：{error}")),
        }
    }
}
