//! Live rename with one cursor per project occurrence.
//!
//! The editor first asks the language server for a safe probe edit, which gives every occurrence
//! the server considers renameable. Those ranges become ordinary multi-cursors: typing, Backspace
//! and Delete update all of them in the open document, without waiting for round trips. Enter keeps
//! the live edits and applies the server's edits for other files; Escape restores the document as
//! one undo step.

use super::transport::Pending;
use super::{LspHost, edit, query, workspace_edit};
use crate::App;
use crate::configure::plain::keys::helix::Range;
use crate::configure::plain::keys::multi;
use crate::i18n::t;
use egui::Context;
use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;

#[path = "rename_input.rs"]
mod input;
pub(crate) use input::handle_keys;

#[derive(Debug)]
pub(crate) struct RenameSession {
    pub(crate) path: PathBuf,
    pub(crate) client: usize,
    pub(crate) request: Option<i64>,
    pub(crate) probe: String,
    pub(crate) versions: HashMap<PathBuf, i64>,
    /// The server's answer to the probe. `None` while the request is in flight.
    pub(crate) edit: Option<Value>,
    /// Whether an import-local alias answer was replaced by a probe at a real use.
    pub(crate) retargeted: bool,
    /// Byte ranges of the occurrences in the active file.
    pub(crate) sites: Vec<(usize, usize)>,
    /// What the reader has typed so far; each cursor has exactly this text.
    pub(crate) typed: String,
    pub(crate) changed: bool,
    /// Whether this session opened the document's explicit undo transaction.
    pub(crate) owns_session: bool,
    pub(crate) live: bool,
    /// The open document before live editing, kept to join it to the cross-file undo step.
    pub(crate) original: String,
    pub(crate) saved_caret: usize,
    pub(crate) saved_selection: Option<(usize, usize)>,
    pub(crate) origin: usize,
}

impl RenameSession {
    pub(crate) fn waiting(&self) -> bool {
        self.edit.is_none()
    }
}

/// Start a rename request at the active caret.
pub(crate) fn start(app: &mut App) {
    let Some(ctx) = edit::context(app) else {
        app.lsp.say(t("lsp-notice-no-server"), false);
        return;
    };
    let (caret, selection) = app
        .state
        .get(app.active)
        .and_then(|state| state.edit.editor.as_ref())
        .map(|doc| (doc.caret(), doc.selection()))
        .unwrap_or((ctx.caret, ctx.selection));
    let mut extra = serde_json::Map::new();
    // The server returns the replacement for every occurrence. A probe that differs from any
    // ordinary identifier guarantees that such edits exist and are observable.
    let probe = format!("silensRenameProbe{}", ctx.client);
    extra.insert("newName".to_owned(), Value::String(probe.clone()));
    let Some(id) = edit::request_at(app, "textDocument/rename", extra) else {
        app.lsp.say(t("lsp-notice-no-server"), false);
        return;
    };
    let versions = app
        .lsp
        .clients
        .get(ctx.client)
        .and_then(|client| client.pending.get(&id))
        .map(|pending| pending.versions.clone())
        .unwrap_or_default();
    let original = active_doc(app).map(|doc| doc.text().into_owned()).unwrap_or_default();
    app.lsp.popup = None;
    app.lsp.signature = None;
    quiet_complete(app, app.active);
    app.lsp.rename = Some(RenameSession {
        path: ctx.path,
        client: ctx.client,
        request: Some(id),
        probe,
        versions,
        edit: None,
        retargeted: false,
        sites: Vec::new(),
        typed: String::new(),
        changed: false,
        owns_session: false,
        live: false,
        original,
        saved_caret: caret,
        saved_selection: selection,
        origin: ctx.caret,
    });
}

fn active_doc(app: &mut App) -> Option<&mut crate::app::edit::doc::Doc> {
    let active = app.active;
    app.state.get_mut(active)?.edit.editor.as_mut()
}

/// Keep word completion out of a rename. Undo, the cursor jumps and the characters typed into
/// the linked ranges all look like typing to the ordinary completion layer otherwise.
pub(super) fn quiet_complete(app: &mut App, active: usize) {
    if let Some(state) = app.state.get_mut(active) {
        state.view.complete.close();
        state.view.complete.suppressed = true;
    }
}

/// Turn the answered probe into live cursors, once the answer has arrived.
pub(crate) fn ensure_live(app: &mut App, ctx: &Context) {
    let Some(session) = app.lsp.rename.as_ref() else { return };
    if session.live {
        return;
    }
    if session.waiting() {
        let alive = session.request.is_some_and(|id| {
            app.lsp
                .clients
                .get(session.client)
                .is_some_and(|client| client.pending.contains_key(&id))
        });
        if !alive
            && !app
                .lsp
                .clients
                .iter()
                .any(|client| client.pending.values().any(|p| p.method == "textDocument/rename"))
        {
            app.lsp.rename = None;
            app.lsp.say(t("lsp-notice-request-failed"), true);
        }
        return;
    }
    let Some((primary_site, extras)) = app.lsp.rename.as_ref().and_then(|session| {
        let primary = session
            .sites
            .iter()
            .position(|(from, to)| session.origin >= *from && session.origin <= *to)
            .or_else(|| (!session.sites.is_empty()).then_some(0))?;
        let extras = session
            .sites
            .iter()
            .enumerate()
            .filter(|(index, _)| *index != primary)
            .map(|(_, &(from, to))| Range::new(from, to))
            .collect();
        Some((session.sites[primary], extras))
    }) else {
        app.lsp.rename = None;
        app.lsp.say(t("lsp-notice-nothing-to-rename"), false);
        return;
    };
    multi::show(ctx, extras);
    quiet_complete(app, app.active);
    let Some(doc) = active_doc(app) else {
        app.lsp.rename = None;
        multi::clear(ctx);
        return;
    };
    doc.move_caret(primary_site.0, false);
    doc.move_caret(primary_site.1, true);
    let owns_session = !doc.session_open();
    if owns_session {
        doc.session(true);
    }
    if let Some(session) = app.lsp.rename.as_mut() {
        session.owns_session = owns_session;
        session.live = true;
    }
    app.lsp.say(t("lsp-rename-live-hint"), false);
    ctx.request_repaint();
}

/// The server answered our probe: remember the occurrences or report why there are none.
pub(super) fn probe_response(
    host: &mut LspHost, id: i64, pending: &Pending, result: &Value, app: &App,
) {
    let Some(session) = host.rename.as_mut() else { return };
    if session.request != Some(id) || pending.path != session.path {
        return;
    }
    if !session.retargeted
        && let Some(extra) = workspace_edit::whole_symbol_probe(result, &session.probe)
    {
        let client = session.client;
        let path = session.path.clone();
        let mut params = extra.as_object().cloned().unwrap_or_default();
        params.insert(
            "textDocument".to_owned(),
            serde_json::json!({"uri": super::client::uri(&path)}),
        );
        let next =
            host.clients[client].request("textDocument/rename", Value::Object(params), &path);
        if let Some(session) = host.rename.as_mut() {
            session.request = Some(next);
            session.retargeted = true;
        }
        return;
    }
    let text = (0..app.tabs.len())
        .find(|&index| app.file_path_of(index).as_deref() == Some(pending.path.as_path()))
        .and_then(|index| query::text_of(app, index));
    let Some(text) = text else {
        host.rename = None;
        host.say(t("lsp-notice-stale"), true);
        return;
    };
    match workspace_edit::rename_sites(result, &pending.path, &text) {
        Ok(sites) if sites.is_empty() => {
            host.rename = None;
            host.say(t("lsp-notice-nothing-to-rename"), false);
        }
        Ok(sites) => {
            session.edit = Some(result.clone());
            session.sites = sites;
            session.request = None;
        }
        Err(error) => {
            host.rename = None;
            host.say(error, true);
        }
    }
}

pub(super) fn response_failed(host: &mut LspHost, id: i64) {
    if host.rename.as_ref().is_some_and(|session| session.request == Some(id)) {
        host.rename = None;
    }
}

fn cancel_waiting(app: &mut App) {
    if let Some(session) = app.lsp.rename.take()
        && let Some(id) = session.request
        && let Some(client) = app.lsp.clients.get_mut(session.client)
    {
        client.pending.remove(&id);
    }
}

fn restore(app: &mut App, active: usize, session: &RenameSession) {
    if let Some(doc) = app.state.get_mut(active).and_then(|state| state.edit.editor.as_mut()) {
        doc.move_caret(session.saved_caret.min(doc.len()), false);
        if let Some((from, to)) = session.saved_selection {
            doc.move_caret(from.min(doc.len()), false);
            doc.move_caret(to.min(doc.len()), true);
        }
    }
}

fn cancel(app: &mut App, ctx: &Context) {
    let Some(session) = app.lsp.rename.take() else { return };
    let active = app.active;
    multi::clear(ctx);
    let changed = session.changed;
    let owns = session.owns_session;
    if let Some(doc) = app.state.get_mut(active).and_then(|state| state.edit.editor.as_mut()) {
        if owns && doc.session_open() {
            doc.session(false);
        }
        if changed && owns {
            doc.undo();
        }
    }
    restore(app, active, &session);
    if changed {
        app.note_edit_changed(active);
    }
    quiet_complete(app, active);
    ctx.request_repaint();
}

fn confirm(app: &mut App, ctx: &Context) {
    let Some(session) = app.lsp.rename.as_ref() else { return };
    if session.typed.is_empty() {
        if session.changed {
            app.lsp.say(t("lsp-notice-new-name-first"), true);
            ctx.request_repaint();
        } else {
            // Enter without typing keeps the original name.
            cancel(app, ctx);
        }
        return;
    }
    let Some(raw) = session.edit.as_ref() else { return };
    let typed = session.typed.clone();
    let probe = session.probe.clone();
    let path = session.path.clone();
    let versions = session.versions.clone();
    let final_edit = workspace_edit::rewrite_new_text(raw, &probe, &typed);
    let plan = workspace_edit::plan_excluding_with_snapshot(
        app,
        &final_edit,
        &app.lsp.clients,
        &versions,
        &path,
    );
    let plan = match plan {
        Ok(plan) => plan,
        Err(error) => {
            cancel(app, ctx);
            app.lsp.say(error, true);
            return;
        }
    };
    let Some(session) = app.lsp.rename.take() else { return };
    let active = app.active;
    multi::clear(ctx);
    if let Some(doc) = app.state.get_mut(active).and_then(|state| state.edit.editor.as_mut())
        && session.owns_session
        && doc.session_open()
    {
        doc.session(false);
    }
    app.note_edit_changed(active);
    let after = active_doc(app).map(|doc| doc.text().into_owned()).unwrap_or_default();
    let active_path = app.file_path_of(active).unwrap_or_else(|| session.path.clone());
    match plan.apply_with_open(app, active, &active_path, session.original.clone(), after) {
        Ok(_) => {
            app.lsp.say(t("lsp-notice-applied"), false);
            quiet_complete(app, active);
        }
        Err(error) => {
            // The other files did not change: undo the live edits too, so confirmation is atomic.
            if let Some(doc) =
                app.state.get_mut(active).and_then(|state| state.edit.editor.as_mut())
            {
                doc.undo();
            }
            restore(app, active, &session);
            app.note_edit_changed(active);
            quiet_complete(app, active);
            app.lsp.say(error, true);
        }
    }
    ctx.request_repaint();
}
