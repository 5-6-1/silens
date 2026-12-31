//! Starting and stopping servers, including remembering a start that failed so the frame
//! driver does not retry it on every tick.

use super::{Client, LspHost, StartFailure, client};
use crate::i18n::{Val, tf};
use std::path::{Path, PathBuf};

impl LspHost {
    /// A configuration instance opened this path for editing; the host syncs it while leased.
    pub(crate) fn lease_document(&mut self, path: std::path::PathBuf) {
        *self.leases.entry(path).or_default() += 1;
    }

    /// Return one instance's lease. The last lease holder closes the document and frees its state.
    pub(crate) fn return_lease(&mut self, path: &std::path::Path) {
        if let Some(count) = self.leases.get_mut(path) {
            if *count > 1 {
                *count -= 1;
                return;
            }
            self.leases.remove(path);
        }
        for index in 0..self.clients.len() {
            let client = &mut self.clients[index];
            if client.docs.remove(path).is_some() {
                client.notify(
                    "textDocument/didClose",
                    serde_json::json!({"textDocument": {"uri": client::uri(path)}}),
                );
            }
        }
        self.release_document(path);
    }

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
            self.release_document(&path);
        }
        self.failed_starts.retain(|f| !(f.root == root && f.language == language));
        self.popup = None;
        self.rename = None;
        self.signature = None;
        self.signature_at = None;
        self.signature_caret = None;
    }

    /// Drop a server that finished starting with nothing left to serve.
    ///
    /// Only an initialized client with no open documents is released: a server still loading
    /// is left alone, and closing documents through `sync_documents` has already sent
    /// `didClose` and dropped their state. The next matching document starts the server again
    /// through the normal approval path, because this is not a deliberate Stop.
    pub(crate) fn release_idle_client(&mut self, index: usize) -> bool {
        let Some(client) = self.clients.get(index) else {
            return false;
        };
        if !client.initialized || !client.docs.is_empty() {
            return false;
        }
        let paths: Vec<std::path::PathBuf> = client.docs.keys().cloned().collect();
        self.clients.remove(index);
        for path in paths {
            self.release_document(&path);
        }
        true
    }

    /// Turning the feature off saves the choice and stops every server immediately.
    pub(crate) fn disable(&mut self) {
        self.config.enabled = false;
        self.config.save();
        let closed: Vec<PathBuf> =
            self.clients.iter().flat_map(|client| client.docs.keys().cloned()).collect();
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
        self.popup = None;
        self.rename = None;
        for path in closed {
            self.release_document(&path);
        }
        self.notice = None;
    }
}
