//! Writing a tab back to disk: the one place a document becomes a file.

use crate::*;

/// Whether this path is the settings file, whose save has to be put into force at once.
fn is_settings(path: &std::path::Path) -> bool {
    crate::settings::path().as_deref() == Some(path)
}

impl App {
    /// The encoding the tab's bytes were read in.
    ///
    /// The editor keeps the label `decode` gave the file; a tab with no editor (a window that
    /// was never made editable) still carries it on its text window. Both answer here so the
    /// write uses the same table the read did.
    fn saved_encoding(&self) -> &'static str {
        if let Some(doc) = self.state.get(self.active).and_then(|state| state.edit.editor.as_ref())
        {
            return doc.encoding();
        }
        match self.tabs.get(self.active).map(|doc| doc.data()) {
            Some(Data::Text(window)) => window.encoding,
            _ => "UTF-8",
        }
    }

    pub(crate) fn save(&mut self) {
        // A binary page holds no text: its bytes were never decoded, so the window is empty and
        // writing it would erase the file. `--cmd save` reached this path and turned a 12-byte
        // PNG into 0 bytes while answering "已保存"; a save that cannot mean anything has to
        // say so instead of writing an empty string.
        if self.state.get(self.active).is_some_and(|state| state.file.binary == Some(true)) {
            let message = "这个文件不是文本，没有可保存的内容".to_owned();
            self.notice_info(message.clone());
            self.notice_error(message);
            return;
        }
        // A tab whose text was never read in — a restored session still waiting for its
        // `pending_load`, or a page the reader has not scrolled to yet — holds an empty model.
        // Writing it would turn a real file into nothing, which is the same accident the binary
        // case above was: "已保存" answering a file that no longer has its bytes.
        // An editor model counts as read in: it holds the whole text the reader is working on.
        let has_model =
            self.state.get(self.active).is_some_and(|state| state.edit.editor.is_some());
        let unread = !has_model
            && self.tabs.get(self.active).is_some_and(|doc| {
                doc.size() > 0
                    && matches!(doc.data(), Data::Text(text) if text.text.is_empty() && !text.eof)
            });
        if unread {
            let message = "这个文件还没读进来，等它载入后再保存".to_owned();
            self.notice_info(message.clone());
            self.notice_error(message);
            return;
        }
        // A member of an archive is read through its parent: writing it would mean rewriting the
        // whole archive, which nothing here can do. Say so instead of answering "已保存" to
        // nothing at all (and instead of `active_text` silently returning `None`).
        if self
            .tabs
            .get(self.active)
            .is_some_and(|doc| matches!(doc.source(), Source::Indirect(..)))
        {
            let message = "这是压缩包里的成员，不能单独保存".to_owned();
            self.notice_info(message.clone());
            self.notice_error(message);
            return;
        }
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
            // Take the disk as it is now: the reader has been told the file changed and that the
            // next save overwrites it. Without this the half-second watch re-flagged the same
            // change the moment the flag was cleared — the warning repeated forever and the
            // second save never got its turn, because the save that would refresh `mtime` is the
            // one the warning stops.
            if let Some(state) = self.state.get_mut(self.active)
                && let Some(Source::Direct(path)) =
                    self.tabs.get(self.active).map(|doc| doc.source().clone())
                && let Ok(meta) = std::fs::metadata(&path)
            {
                state.file.mtime = meta.modified().ok();
                state.file.disk_len = meta.len();
            }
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
        // Back into the bytes it came from: GBK stays GBK, UTF-16 keeps its mark.
        let encoding = self.saved_encoding();
        let encoded = crate::encoding::encode(&written, encoding);
        // Windows refuses to write a file this process has mapped (os error 1224). A tab keeps
        // its mapping so a configuration switch can hand it back; for the write it has to go.
        if let Some(state) = self.state.get_mut(self.active) {
            state.file.mapped = None;
        }
        match super::atomic::write_atomically(&path, &encoded) {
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
                // The settings file is a file like any other, so it is edited here rather than in
                // a window of its own: saving it has to put it into force now, or "change it in the
                // editor and it takes effect" would only be true after a restart.
                if is_settings(&path) {
                    self.reload_settings();
                    self.notice_info("设置已重新载入".to_owned());
                }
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
        let Some((path, _)) = self.active_text() else {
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
        self.save_as_to(&target);
    }

    /// Write the active text and make the tab belong to the chosen file.
    fn save_as_to(&mut self, target: &std::path::Path) {
        if self.state.get(self.active).is_some_and(|state| state.file.binary == Some(true)) {
            let message = "这个文件不是文本，没有可保存的内容".to_owned();
            self.notice_info(message.clone());
            self.notice_error(message);
            return;
        }
        let Some((_, text)) = self.active_text() else {
            return;
        };
        let crlf = matches!(
            self.tabs.get(self.active).map(|doc| doc.data()),
            Some(Data::Text(window)) if window.crlf
        );
        let written = super::status::convert_line_endings(&text, crlf);
        let encoding = self.saved_encoding();
        let encoded = crate::encoding::encode(&written, encoding);
        // Saving over the current file needs the same unmapping as an ordinary save on Windows.
        if let Some(state) = self.state.get_mut(self.active) {
            state.file.mapped = None;
        }
        match super::atomic::write_atomically(target, &encoded) {
            Ok(()) => {
                let adopted = Document::open(target).and_then(|mut doc| {
                    doc.load_text_window(0, super::files_window::first_window_bytes())?;
                    Ok(doc)
                });
                match adopted {
                    Ok(doc) => {
                        self.tabs[self.active] = doc;
                        if let Some(state) = self.state.get_mut(self.active) {
                            state.file.untitled = false;
                            state.edit.dirty = false;
                            state.edit.saved = crate::Snapshot::of(&text, crlf);
                            state.edit.hash_job = None;
                            if let Ok(meta) = std::fs::metadata(target) {
                                state.file.mtime = meta.modified().ok();
                                state.file.disk_len = meta.len();
                            }
                        }
                        self.conflicts.remove(&self.active);
                        // The text has a file now; the crash copy it used to need is in the way.
                        self.forget_backup(self.active);
                        self.notice_info(format!("已保存 {}", target.display()));
                    }
                    Err(error) => self.notice_error(format!("另存失败：{error}")),
                }
            }
            Err(error) => self.notice_error(format!("另存失败：{error}")),
        }
    }
}

#[cfg(test)]
mod tests {
    fn directory(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("jo-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a save-as fixture directory");
        dir
    }

    #[test]
    fn save_as_adopts_the_target_and_keeps_tracking_new_edits() {
        let dir = directory("save-as-adopt");
        let source = dir.join("source.txt");
        let target = dir.join("target.txt");
        std::fs::write(&source, b"old\r\ntext\r\n").expect("the source fixture");
        let mut app = crate::App::new();
        app.open(source);
        app.state[0].edit.editor = Some(crate::app::doc::Doc::new("new\ntext\n".to_owned()));
        app.state[0].edit.dirty = true;

        app.save_as_to(&target);

        assert_eq!(app.active_text().expect("an active file").0, target);
        assert_eq!(std::fs::read(&target).expect("the saved copy"), b"new\r\ntext\r\n");
        assert!(!app.state[0].edit.dirty, "the save-as target is the saved baseline");
        assert_eq!(app.state[0].edit.saved, crate::Snapshot::of("new\ntext\n", true));
        app.state[0].edit.editor.as_mut().expect("the editor").insert("!");
        app.note_edit_changed(0);
        assert!(app.state[0].edit.dirty, "a later edit is unsaved again");
        std::fs::remove_dir_all(dir).expect("clean up the save-as fixture");
    }

    #[test]
    fn a_failed_save_as_leaves_the_original_tab_dirty() {
        let dir = directory("save-as-failure");
        let source = dir.join("source.txt");
        std::fs::write(&source, "old").expect("the source fixture");
        let mut app = crate::App::new();
        app.open(source.clone());
        app.state[0].edit.editor = Some(crate::app::doc::Doc::new("new".to_owned()));
        app.state[0].edit.dirty = true;

        app.save_as_to(&dir.join("missing").join("target.txt"));

        assert_eq!(app.active_text().expect("the original file").0, source);
        assert!(app.state[0].edit.dirty, "a failed write must not discard the unsaved mark");
        std::fs::remove_dir_all(dir).expect("clean up the save-as fixture");
    }

    #[test]
    fn a_binary_page_is_never_written_back() {
        // The bytes were never decoded, so the window is empty. Writing it erased the file while
        // the command line answered "已保存"; a save with nothing to save must refuse instead.
        let dir = directory("save-binary");
        let file = dir.join("picture.png");
        let bytes = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR\0\0\0\0IEND".to_vec();
        std::fs::write(&file, &bytes).expect("the binary fixture");
        let mut app = crate::App::new();
        app.open(file.clone());
        assert_eq!(app.state[0].file.binary, Some(true), "the head says these bytes are not text");

        app.save();

        assert_eq!(
            std::fs::read(&file).expect("the file is still there"),
            bytes,
            "a binary page must never be erased"
        );
        let answer = crate::app::ui::notice::answer_for(app.notice.as_ref());
        assert!(answer.starts_with("error: "), "the command line must not claim success: {answer}");
        std::fs::remove_dir_all(dir).expect("clean up the binary fixture");
    }

    #[test]
    fn a_gbk_file_is_written_back_as_gbk() {
        // "中文" in GBK: the label the tab carries decides the table the save uses.
        let dir = directory("save-gbk");
        let file = dir.join("gbk.txt");
        std::fs::write(&file, [0xD6, 0xD0, 0xCE, 0xC4]).expect("the GBK fixture");
        let mut app = crate::App::new();
        app.open(file.clone());
        app.ensure_buffer();
        let editor = app.state[0].edit.editor.as_mut().expect("a GBK text tab is editable");
        assert_eq!(editor.encoding(), "GBK", "the tab must remember what it was read as");
        editor.insert("测试");
        app.state[0].edit.dirty = true;

        app.save();

        // The caret sits at 0, so the typed text lands in front: 「测试中文」, still as GBK.
        assert_eq!(
            std::fs::read(&file).expect("the saved file"),
            [0xB2, 0xE2, 0xCA, 0xD4, 0xD6, 0xD0, 0xCE, 0xC4],
            "a save must keep the file in the encoding it was read in"
        );
        std::fs::remove_dir_all(dir).expect("clean up the GBK fixture");
    }

    #[test]
    fn a_save_does_not_add_a_trailing_newline() {
        // A file with no final newline must come back byte for byte. A save that appends one
        // turns a tidy 743-byte file into 744 bytes and grows a line the reader never wrote.
        let dir = directory("save-no-final-newline");
        let file = dir.join("plain.txt");
        std::fs::write(&file, b"one\ntwo").expect("the fixture");
        let mut app = crate::App::new();
        app.open(file.clone());
        app.ensure_buffer();
        app.save();

        assert_eq!(std::fs::read(&file).expect("the saved file"), b"one\ntwo", "no newline added");
        std::fs::remove_dir_all(dir).expect("clean up the fixture");
    }
}

#[cfg(test)]
#[path = "save_tests.rs"]
mod save_tests;
