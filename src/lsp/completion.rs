//! Automatic completion after typing, and proof that a reply belongs to the current request.

use super::{LspHost, LspSession, edit, query};
use crate::App;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Snapshot {
    pub(super) path: PathBuf,
    pub(super) hash: u64,
    pub(super) caret: usize,
    pub(super) len: usize,
}

#[derive(Clone, Debug)]
pub(crate) struct CompletionTyping {
    snapshot: Snapshot,
    sent: bool,
    trigger: Option<char>,
}

impl CompletionTyping {
    pub(crate) fn is_for(&self, path: &Path) -> bool {
        self.snapshot.path == path
    }
}

/// The one completion request whose answer may still replace the visible list.
#[derive(Clone, Debug)]
pub(crate) struct CompletionRequest {
    pub(crate) client: usize,
    pub(crate) id: i64,
    path: PathBuf,
    caret: usize,
    hash: u64,
    pub(crate) automatic: bool,
}

impl CompletionRequest {
    pub(crate) fn is_for(&self, path: &Path) -> bool {
        self.path == path
    }
}

pub(crate) fn remember(
    session: &mut LspSession, client: usize, id: i64, path: &Path, caret: usize, hash: u64,
    automatic: bool,
) {
    session.completion_request =
        Some(CompletionRequest { client, id, path: path.to_path_buf(), caret, hash, automatic });
    if !automatic {
        // A manual list must not be followed by a second automatic one for the same typing.
        session.completion_typing = None;
    }
}

/// A reply is usable only for the newest request, at the caret and text that prompted it.
pub(super) fn latest(
    host: &LspHost, session: &mut LspSession, app: &App, client: usize, id: i64,
) -> Option<CompletionRequest> {
    let current = session
        .completion_request
        .as_ref()
        .is_some_and(|request| request.client == client && request.id == id);
    if !current {
        return None;
    }
    let request = session.completion_request.take()?;
    // The host is outside `app` while a tick is running, so use the live client list here.
    let ctx = edit::context_with(app, &host.clients)?;
    let current = ctx.client == client
        && ctx.path == request.path
        && ctx.caret == request.caret
        && query::hash_text(&ctx.text) == request.hash;
    current.then_some(request)
}

/// Automatic failures are silent, and a transient manual error leaves nothing to show.
pub(super) fn failed(session: &mut LspSession, client: usize, id: i64, error: &Value) -> bool {
    let Some(request) = session
        .completion_request
        .as_ref()
        .filter(|request| request.client == client && request.id == id)
    else {
        return false;
    };
    let transient = matches!(error.get("code").and_then(Value::as_i64), Some(-32802..=-32800));
    let automatic = request.automatic;
    session.completion_request = None;
    automatic || transient
}

pub(super) fn trigger_for(ch: char, advertised: &[String]) -> Value {
    if advertised.iter().any(|trigger| trigger == &ch.to_string()) {
        json!({"triggerKind": 2, "triggerCharacter": ch.to_string()})
    } else {
        json!({"triggerKind": 1})
    }
}

pub(super) fn inserted_char(
    previous: &Snapshot, next: &Snapshot, text: &str, advertised: &[String],
) -> Option<char> {
    if previous.path != next.path || next.len <= previous.len || next.caret <= previous.caret {
        return None;
    }
    // Only a pure insertion moves the caret by exactly the number of added bytes. Backspace,
    // selection replacement, an accepted completion and formatting do not reopen a list.
    if next.len - previous.len != next.caret - previous.caret {
        return None;
    }
    let ch = text.get(..next.caret)?.chars().next_back()?;
    let identifier = ch.is_alphanumeric() || ch == '_';
    (identifier || advertised.iter().any(|trigger| trigger == &ch.to_string())).then_some(ch)
}

/// Ask once per edited revision, after document synchronization has debounced the typing.
pub(super) fn refresh(host: &mut LspHost, session: &mut LspSession, app: &App) {
    let Some(ctx) = edit::context_with(app, &host.clients) else {
        session.completion_request = None;
        session.completion_typing = None;
        return;
    };
    let snapshot = Snapshot {
        path: ctx.path.clone(),
        hash: query::hash_text(&ctx.text),
        caret: ctx.caret,
        len: ctx.text.len(),
    };
    if let Some(request) = &session.completion_request {
        let current = request.client == ctx.client
            && request.path == snapshot.path
            && request.caret == snapshot.caret
            && request.hash == snapshot.hash;
        if current && session.popup.is_none() {
            session.completion_typing =
                Some(CompletionTyping { snapshot, sent: true, trigger: None });
            return;
        }
        session.completion_request = None;
    }
    if session.popup.is_some() {
        session.completion_typing = Some(CompletionTyping { snapshot, sent: true, trigger: None });
        return;
    }
    let changed =
        session.completion_typing.as_ref().map(|state| &state.snapshot) != Some(&snapshot);
    if changed {
        let trigger = session.completion_typing.as_ref().and_then(|previous| {
            inserted_char(
                &previous.snapshot,
                &snapshot,
                &ctx.text,
                &host.clients[ctx.client].completion_triggers,
            )
        });
        session.completion_typing =
            Some(CompletionTyping { snapshot: snapshot.clone(), sent: false, trigger });
    }
    let Some(state) = session.completion_typing.as_ref() else { return };
    let Some(ch) = state.trigger.filter(|_| !state.sent) else { return };
    let clean = host.clients[ctx.client].docs.get(&ctx.path).is_some_and(|sync| sync.clean);
    if !clean || !host.clients[ctx.client].completion {
        return;
    }
    let params = json!({
        "textDocument": {"uri": super::client::uri(&ctx.path)},
        "position": {"line": ctx.line, "character": ctx.character},
        "context": trigger_for(ch, &host.clients[ctx.client].completion_triggers),
    });
    let id = host.clients[ctx.client].request_for(
        "textDocument/completion",
        params,
        &ctx.path,
        session.id,
    );
    if let Some(state) = session.completion_typing.as_mut() {
        state.sent = true;
    }
    remember(session, ctx.client, id, &ctx.path, ctx.caret, snapshot.hash, true);
}
