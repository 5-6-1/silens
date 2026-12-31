//! Keeping language servers in step with editor buffers and real saves.

use super::client::DocumentSync;
use super::{DEBOUNCE, LspHost, client, config, documents, query};
use std::path::{Path, PathBuf};
use std::time::Instant;

impl LspHost {
    /// Tell running servers when a real file save happened; rustc warnings refresh on save.
    pub(crate) fn file_saved(&mut self, path: &Path) {
        for client in &mut self.clients {
            if !client.initialized || !client.docs.contains_key(path) {
                continue;
            }
            let uri = client::uri(path);
            client
                .notify("textDocument/didSave", serde_json::json!({"textDocument": {"uri": uri}}));
            if client.pull_diagnostics {
                client.request(
                    "textDocument/diagnostic",
                    serde_json::json!({"textDocument": {"uri": uri}}),
                    path,
                );
            }
            if client.semantic_tokens {
                client.request(
                    "textDocument/semanticTokens/full",
                    serde_json::json!({"textDocument": {"uri": uri}}),
                    path,
                );
            }
        }
    }

    /// Ask again after the reader turns semantic colour back on.
    pub(crate) fn refresh_semantic(&mut self) {
        for client in &mut self.clients {
            if !client.initialized || !client.semantic_tokens {
                continue;
            }
            let paths: Vec<PathBuf> = client
                .docs
                .iter()
                .filter(|(_, sync)| sync.clean)
                .map(|(path, _)| path.clone())
                .collect();
            for path in paths {
                client.request(
                    "textDocument/semanticTokens/full",
                    serde_json::json!({"textDocument": {"uri": client::uri(&path)}}),
                    &path,
                );
            }
        }
    }

    /// Open new documents and send debounced incremental changes. Versions only ever increase.
    /// Returns documents edited since their last sync, whose published diagnostics are stale.
    pub(super) fn sync_documents(&mut self, client_index: usize, app: &crate::App) -> Vec<PathBuf> {
        if !self.clients[client_index].initialized {
            return Vec::new();
        }
        let leases: std::collections::BTreeSet<PathBuf> = self.leases.keys().cloned().collect();
        let client = &mut self.clients[client_index];
        let mut seen = Vec::new();
        let mut stale = Vec::new();
        let mut pulls = Vec::new();
        let mut colour = Vec::new();
        for tab in 0..app.tabs.len() {
            let Some(path) = app.file_path_of(tab) else { continue };
            if !leases.contains(&path) {
                continue;
            }
            if config::language_of(path.as_path()) != Some(client.language.as_str()) {
                continue;
            }
            if config::project_root(&path) != client.root {
                continue;
            }
            let Some(text) = query::text_of(app, tab) else { continue };
            seen.push(path.clone());
            let hash = query::hash_text(&text);
            let uri = client::uri(&path);
            match client.docs.get_mut(&path) {
                None => {
                    client.notify(
                        "textDocument/didOpen",
                        serde_json::json!({"textDocument": {
                            "uri": uri, "languageId": client.language, "version": 1, "text": &text
                        }}),
                    );
                    pulls.push(path.clone());
                    if client.semantic_tokens {
                        colour.push(path.clone());
                    }
                    client.docs.insert(
                        path,
                        DocumentSync {
                            version: 1,
                            hash,
                            sent_text: text,
                            clean: true,
                            last_change: Instant::now(),
                        },
                    );
                }
                Some(sync) if sync.hash != hash => {
                    sync.hash = hash;
                    sync.clean = false;
                    sync.last_change = Instant::now();
                    stale.push(path);
                }
                Some(sync) if !sync.clean && sync.last_change.elapsed() >= DEBOUNCE => {
                    if let Some(change) = documents::incremental_change(&sync.sent_text, &text) {
                        sync.version += 1;
                        sync.clean = true;
                        sync.sent_text = text;
                        let version = sync.version;
                        client.notify(
                            "textDocument/didChange",
                            serde_json::json!({
                                "textDocument": {"uri": uri, "version": version},
                                "contentChanges": [{
                                    "range": {
                                        "start": {"line": change.start.0, "character": change.start.1},
                                        "end": {"line": change.end.0, "character": change.end.1}
                                    },
                                    "text": change.text
                                }]
                            }),
                        );
                        pulls.push(path.clone());
                        if client.semantic_tokens {
                            colour.push(path.clone());
                        }
                    } else {
                        sync.clean = true;
                        pulls.push(path.clone());
                        if client.semantic_tokens {
                            colour.push(path.clone());
                        }
                    }
                }
                Some(_) => {}
            }
        }
        let gone: Vec<PathBuf> =
            client.docs.keys().filter(|path| !seen.contains(path)).cloned().collect();
        for path in &gone {
            let client = &mut self.clients[client_index];
            client.docs.remove(path);
            client.notify(
                "textDocument/didClose",
                serde_json::json!({"textDocument": {"uri": client::uri(path)}}),
            );
        }
        for path in &gone {
            self.release_document(path);
        }
        if self.clients[client_index].pull_diagnostics && !pulls.is_empty() {
            for path in pulls {
                let uri = client::uri(&path);
                self.clients[client_index].request(
                    "textDocument/diagnostic",
                    serde_json::json!({"textDocument": {"uri": uri}}),
                    &path,
                );
            }
        }
        for path in colour {
            self.clients[client_index].request(
                "textDocument/semanticTokens/full",
                serde_json::json!({"textDocument": {"uri": client::uri(&path)}}),
                &path,
            );
        }
        stale
    }

    /// Drop every piece of per-document language state once the document is no longer open.
    pub(crate) fn release_document(&mut self, path: &Path) {
        self.diagnostics.remove(path);
        self.inlay.remove(path);
        self.inlay_at.remove(path);
        self.on_type_at.remove(path);
        self.semantic.remove(path);
        if self.completion_request.as_ref().is_some_and(|request| request.is_for(path)) {
            self.completion_request = None;
        }
        if self.completion_typing.as_ref().is_some_and(|typing| typing.is_for(path)) {
            self.completion_typing = None;
        }
        if self.popup.as_ref().is_some_and(|popup| popup.origin.as_deref() == Some(path)) {
            self.popup = None;
            self.popup_list = None;
        }
        if self.rename.as_ref().is_some_and(|rename| rename.path == path) {
            self.rename = None;
        }
        if self.snippet.as_ref().is_some_and(|snippet| snippet.is_for(path)) {
            self.snippet = None;
        }
        let stale_signature = self.signature_at.as_ref().is_some_and(|(at, _, _)| at == path)
            || self.signature_caret.as_ref().is_some_and(|(at, _, _)| at == path);
        if stale_signature {
            self.signature = None;
            self.signature_at = None;
            self.signature_caret = None;
        }
        self.pointer_hover = None;
        if self.hover_active.as_ref().is_some_and(|hover| hover.path == path) {
            self.hover_active = None;
            self.hover_card = None;
            self.hover_left = None;
            self.hover_track = None;
        }
    }
}

#[cfg(test)]
#[path = "sync_tests.rs"]
mod tests;
