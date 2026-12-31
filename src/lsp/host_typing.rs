//! Inlay hints, on-type formatting, signature help and request expiry.

use super::client;
use super::edit;
use super::query;
use std::time::Instant;

impl super::LspHost {
    /// Ask for hints whenever an open document's revision differs from the one requested.
    pub(super) fn refresh_inlay(&mut self, app: &crate::App) {
        for tab in 0..app.tabs.len() {
            let Some(path) = app.file_path_of(tab) else { continue };
            let Some(text) = query::text_of(app, tab) else { continue };
            let Some(rev) =
                app.state.get(tab).and_then(|s| s.edit.editor.as_ref()).map(|d| d.revision())
            else {
                continue;
            };
            if self.inlay_at.get(&path) == Some(&rev) {
                continue;
            }
            let Some(client) = self
                .status_for(&path)
                .map(|c| (c.root.clone(), c.language.clone(), c.initialized, c.inlay_hints))
            else {
                continue;
            };
            let index =
                self.clients.iter().position(|c| c.root == client.0 && c.language == client.1);
            let Some(index) = index else { continue };
            if !self.config.enabled || !self.config.inlay_hints || !client.2 || !client.3 {
                self.inlay_at.insert(path.clone(), rev);
                self.inlay.remove(&path);
                continue;
            }
            if !self.clients[index].docs.get(&path).is_some_and(|d| d.clean) {
                continue;
            }
            self.inlay_at.insert(path.clone(), rev);
            let (end_line, end_character) = super::documents::end_position(&text);
            let params = serde_json::json!({
                "textDocument": {"uri": client::uri(&path)},
                "range": {
                    "start": {"line": 0, "character": 0},
                    "end": {"line": end_line, "character": end_character}
                }
            });
            self.clients[index].request("textDocument/inlayHint", params, &path);
        }
    }

    /// Optional on-type formatting, off by default: only a server-advertised trigger typed by
    /// the reader asks for it, once per revision.
    pub(super) fn on_type(&mut self, app: &crate::App) {
        if !self.config.enabled || !self.config.on_type_formatting {
            return;
        }
        let Some(ctx) = edit::context_with(app, &self.clients) else { return };
        let Some(doc) = app.state.get(app.active).and_then(|s| s.edit.editor.as_ref()) else {
            return;
        };
        let rev = doc.revision();
        if self.on_type_at.get(&ctx.path) == Some(&rev) {
            return;
        }
        let first = !self.on_type_at.contains_key(&ctx.path);
        self.on_type_at.insert(ctx.path.clone(), rev);
        if first {
            return;
        }
        let Some(ch) = ctx.text[..ctx.caret].chars().next_back() else { return };
        let triggers = &self.clients[ctx.client].on_type_triggers;
        if !triggers.iter().any(|t| t == &ch.to_string()) {
            return;
        }
        let options = serde_json::json!({"tabSize": usize::from(app.settings.tab_width), "insertSpaces": !app.settings.indent_tabs});
        let params = serde_json::json!({
            "textDocument": {"uri": client::uri(&ctx.path)},
            "position": {"line": ctx.line, "character": ctx.character},
            "ch": ch.to_string(),
            "options": options
        });
        self.clients[ctx.client].request("textDocument/onTypeFormatting", params, &ctx.path);
    }

    /// Ask for signature help after the reader types an opening parenthesis or argument comma.
    pub(super) fn refresh_signature(&mut self, app: &crate::App, session: &mut super::LspSession) {
        if !self.config.enabled {
            return;
        }
        let Some(ctx) = edit::context_with(app, &self.clients) else { return };
        let hash = query::hash_text(&ctx.text);
        let here = (ctx.path.clone(), hash, ctx.caret);
        let mut jumped = false;
        if let Some((last_path, last_hash, last_caret)) = &session.signature_caret
            && (*last_path != ctx.path || *last_hash == hash && *last_caret != ctx.caret)
        {
            // Either a plain caret move or a jump to another file: the old call is no longer
            // under the caret, so do not leave its signature hovering over the new place.
            session.signature = None;
            jumped = true;
        }
        session.signature_caret = Some(here.clone());
        if session.signature_at.as_ref() == Some(&here) {
            return;
        }
        let first = session.signature_at.is_none();
        if jumped {
            session.signature_at = Some(here);
            return;
        }
        let Some(ch) = ctx.text[..ctx.caret.min(ctx.text.len())].chars().next_back() else {
            session.signature = None;
            session.signature_at = Some(here);
            return;
        };
        if matches!(ch, ')' | ';' | '}') {
            session.signature = None;
            session.signature_at = Some(here);
            return;
        }
        if first || !matches!(ch, '(' | ',') || !self.clients[ctx.client].signature_help {
            session.signature_at = Some(here);
            return;
        }
        // A request describes the document version the server already has. Do not ask from
        // the new caret until the matching debounced didChange has actually gone out.
        if !signature_synced(self.clients[ctx.client].docs.get(&ctx.path), hash) {
            return;
        }
        session.signature_at = Some(here);
        let params = edit::signature_params(
            &client::uri(&ctx.path),
            ctx.line,
            ctx.character,
            Some(ch),
            session.signature.is_some(),
        );
        self.clients[ctx.client].request_for(
            "textDocument/signatureHelp",
            params,
            &ctx.path,
            session.id,
        );
    }

    pub(super) fn expire(&mut self, index: usize) {
        if matches!(self.clients[index].status, client::Status::Failed) {
            return;
        }
        let now = Instant::now();
        let mut expired = Vec::new();
        for (id, pending) in &self.clients[index].pending {
            if now.duration_since(pending.sent) > client::SLOW_REQUEST {
                expired.push((*id, pending.method.clone()));
            }
        }
        let mut first = None;
        for (id, method) in expired {
            self.clients[index].pending.remove(&id);
            first.get_or_insert(method);
        }
        if let Some(method) = first {
            let message = crate::i18n::tf(
                "lsp-notice-timeout",
                &[
                    ("name", crate::i18n::Val::Text(&self.clients[index].command)),
                    ("method", crate::i18n::Val::Text(&method)),
                ],
            );
            self.say(message.clone(), true);
            self.clients[index].message = crate::i18n::t("lsp-failure-timeout");
        }
    }
}

pub(super) fn signature_synced(sync: Option<&client::DocumentSync>, hash: u64) -> bool {
    sync.is_some_and(|sync| sync.clean && sync.hash == hash)
}

#[cfg(test)]
#[path = "host_typing_tests.rs"]
mod tests;
