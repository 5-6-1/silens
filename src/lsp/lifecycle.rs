//! Starting and stopping servers, including remembering a start that failed so the frame
//! driver does not retry it on every tick.

use super::{Client, LspHost, StartFailure};
use crate::i18n::{Val, tf};
use std::path::Path;

impl LspHost {
    pub(crate) fn start(&mut self, root: &Path, language: &str, command: &str) {
        if !self.config.enabled {
            return;
        }
        self.failed_starts.retain(|f| !(f.root == root && f.language == language));
        self.stopped.retain(|(stopped, lang)| !(stopped == root && lang == language));
        match Client::spawn(root, language, command) {
            Ok(mut client) => {
                client.initialize();
                self.clients.push(client);
            }
            Err(error) => {
                let notice = tf("lsp-panel-start-failed", &[("message", Val::Text(&error))]);
                self.failed_starts.push(StartFailure {
                    root: root.to_path_buf(),
                    language: language.to_owned(),
                    command: command.to_owned(),
                    message: error,
                });
                self.say(notice, true);
            }
        }
    }

    /// Stop the server for a project language and drop what it had reported. The approval
    /// stays on disk; the reader can start it again with one click.
    pub(crate) fn stop(&mut self, root: &Path, language: &str) {
        if !self.is_stopped(root, language) {
            self.stopped.push((root.to_path_buf(), language.to_owned()));
        }
        let mut closed = Vec::new();
        self.clients.retain(|client| {
            let drop = client.root == root && client.language == language;
            if drop {
                closed.extend(client.docs.keys().cloned());
            }
            !drop
        });
        for path in closed {
            self.diagnostics.remove(&path);
            self.inlay.remove(&path);
            self.inlay_at.remove(&path);
            self.on_type_at.remove(&path);
            self.semantic.remove(&path);
        }
        self.failed_starts.retain(|f| !(f.root == root && f.language == language));
        self.popup = None;
        self.rename = None;
        self.signature = None;
        self.signature_at = None;
        self.signature_caret = None;
        self.pending_edit = None;
    }

    /// Turning the feature off saves the choice and stops every server immediately.
    pub(crate) fn disable(&mut self) {
        self.config.enabled = false;
        self.config.save();
        self.clients.clear();
        self.failed_starts.clear();
        self.stopped.clear();
        self.diagnostics.clear();
        self.inlay.clear();
        self.inlay_at.clear();
        self.on_type_at.clear();
        self.semantic.clear();
        self.signature = None;
        self.signature_at = None;
        self.signature_caret = None;
        self.pending_edit = None;
        self.popup = None;
        self.rename = None;
        self.notice = None;
    }
}
