//! Writing a tab back to disk: the one place a document becomes a file.

use crate::i18n::{self, Val};
use crate::*;

/// Whether this path is the settings file, whose save has to be put into force at once.
pub(super) fn is_settings(path: &std::path::Path) -> bool {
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
        // Why a save would mean nothing is decided in `save_gate`, which is also where the tests
        // that pin those refusals live.
        if let Some(message) = super::save_gate::refusal(self) {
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
        if std::env::var_os("SILENS_SAVE_TRACE").is_some() {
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
            let source = self.state.tabs.get(self.active).map(|doc| doc.source().clone());
            if let Some(state) = self.state.get_mut(self.active)
                && let Some(Source::Direct(path)) = source
                && let Ok(meta) = std::fs::metadata(&path)
            {
                state.file.mtime = meta.modified().ok();
                state.file.disk_len = meta.len();
            }
            self.notice_info(i18n::t("save-changed-on-disk"));
            return;
        }
        // Ctrl+S is an undo checkpoint: the typing before it is one finished step, and typing
        // after it starts another. Explicit sessions (`i` … Escape) own their own boundaries.
        self.break_active_typing();
        let Some((path, text)) = self.active_text() else {
            return;
        };
        if super::settings_write::refuse(self, &path, &text) {
            return;
        }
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
                self.notice_info(i18n::tf(
                    "save-done",
                    &[("path", Val::Str(path.display().to_string()))],
                ));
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
                self.lsp.file_saved(&path);
                // The text is on disk now: the copy kept for a crash is the older one.
                self.forget_backup(self.active);
                // The settings file is a file like any other, so it is edited here rather than in
                // a window of its own: saving it has to put it into force now, or "change it in the
                // editor and it takes effect" would only be true after a restart.
                if is_settings(&path) {
                    self.reload_settings();
                    self.notice_info(i18n::t("save-settings-reloaded"));
                }
            }
            Err(error) => {
                // A hint, not just `status`: a failed save that only touches the status line is
                // invisible next to the position, and the `--cmd` answer said "ok saved".
                self.notice_info(i18n::tf(
                    "save-failed",
                    &[("error", Val::Str(error.to_string()))],
                ));
                self.notice_error(i18n::tf(
                    "save-failed",
                    &[("error", Val::Str(error.to_string()))],
                ));
            }
        }
    }

    pub(crate) fn save_as(&mut self) {
        let Some((path, _)) = self.active_text() else {
            return;
        };
        let name = if self.state.get(self.active).is_some_and(|state| state.file.untitled) {
            // Untitled tabs default to the bare name; the extension is the user's choice.
            i18n::t("save-untitled")
        } else {
            path.file_name().map_or_else(
                || "untitled.txt".to_owned(),
                |name| name.to_string_lossy().into_owned(),
            )
        };
        let Some(target) = crate::app::ui::file_dialog::save_as(name) else {
            return;
        };
        self.save_as_to(&target);
    }

    /// Write the active text and make the tab belong to the chosen file.
    pub(super) fn save_as_to(&mut self, target: &std::path::Path) {
        if self.state.get(self.active).is_some_and(|state| state.file.binary == Some(true)) {
            let message = i18n::t("save-not-text");
            self.notice_info(message.clone());
            self.notice_error(message);
            return;
        }
        let Some((_, text)) = self.active_text() else {
            return;
        };
        if super::settings_write::refuse(self, target, &text) {
            return;
        }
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
                        // The saved text is no longer an unsaved buffer — drop the copy kept
                        // under the identity the tab had before it adopted the new path.
                        self.forget_backup(self.active);
                        let active = self.active;
                        let previous_config = self.resolved_config_for(active);
                        let previous_parameters = self
                            .state
                            .get(active)
                            .map(|state| state.file.parameters.clone())
                            .unwrap_or_default();
                        let mut kept_instance =
                            self.state.get_mut(active).and_then(|state| state.instance.take());
                        self.cancel_tab_work(active);
                        self.state.tabs[active] = doc;
                        if let Some(state) = self.state.get_mut(active) {
                            state.file.parameters = previous_parameters;
                        }
                        crate::app::startup::apply_file_rule(self, active);
                        if self.resolved_config_for(active) == previous_config
                            && let Some(instance) = kept_instance.as_mut()
                        {
                            if instance.lsp_lease.as_deref() != Some(target) {
                                if let Some(old) = instance.lsp_lease.take() {
                                    self.lsp.return_lease(&old);
                                }
                                self.lsp.lease_document(target.to_path_buf());
                                instance.lsp_lease = Some(target.to_path_buf());
                            }
                            if let Some(state) = self.state.get_mut(active) {
                                state.instance = kept_instance;
                            }
                        } else if let Some(instance) = kept_instance
                            && let Some(old) = instance.lsp_lease
                        {
                            self.lsp.return_lease(&old);
                        }
                        if let Some(state) = self.state.get_mut(active) {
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
                        self.notice_info(i18n::tf(
                            "save-done",
                            &[("path", Val::Str(target.display().to_string()))],
                        ));
                        // A save-as changes which file the session must restore.
                        self.persist();
                        self.lsp.file_saved(target);
                    }
                    Err(error) => self.notice_error(i18n::tf(
                        "save-as-failed",
                        &[("error", Val::Str(error.to_string()))],
                    )),
                }
            }
            Err(error) => self.notice_error(i18n::tf(
                "save-as-failed",
                &[("error", Val::Str(error.to_string()))],
            )),
        }
    }
}

#[cfg(test)]
#[path = "save_behavior_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "save_tests.rs"]
mod save_tests;
