//! Applying a chosen completion and forwarding server commands that accompany it.

use super::super::{LspSession, PopupItem, edit};
use crate::App;
use crate::i18n::t;
use serde_json::Value;

/// Insert a completion with its optional import edits as one undo step, then place the caret.
pub(super) fn accept(
    app: &mut App, lsp: &mut LspSession, item: &PopupItem, origin: Option<&std::path::Path>,
) {
    let Some((start, end)) = item.range else { return };
    let Some(ctx) = edit::context(app) else {
        app.lsp.say(t("lsp-notice-no-server"), false);
        return;
    };
    if origin.is_some_and(|origin| origin != ctx.path) {
        return;
    }
    let text = ctx.text;
    let start = start.min(text.len());
    let end = end.min(text.len()).max(start);
    let mut extras = match edit::byte_edits(&text, &item.additional_edits) {
        Ok(edits) => edits,
        Err(error) => {
            app.lsp.say(error, true);
            return;
        }
    };
    // Additional edits before the completion move its insertion point.
    let shift: isize = extras
        .iter()
        .filter(|(_, to, _)| *to <= start)
        .map(|(from, to, new_text)| new_text.len() as isize - (*to - *from) as isize)
        .sum();
    let base = (start as isize + shift).max(0) as usize;
    let inserted = item.insert.len();
    let selection = item.selection.unwrap_or((inserted, inserted));
    let sel_start = base + selection.0.min(inserted);
    let sel_end = base + selection.1.min(inserted).max(selection.0.min(inserted));
    extras.push((start, end, item.insert.clone()));
    let mut snippet = super::super::snippet::SnippetSession::begin(
        &item.tab_stops,
        base,
        item.insert.len(),
        ctx.path.clone(),
    );
    let index = app.active;
    let changed =
        app.state.get_mut(index).and_then(|s| s.edit.editor.as_mut()).is_some_and(|doc| {
            if let Some(session) = &mut snippet {
                session.open_undo(doc);
            }
            let changed = doc.apply_lsp_edits(&extras);
            if !changed && snippet.as_ref().is_some_and(|session| session.owns_undo()) {
                doc.end_session();
            }
            changed
        });
    if !changed {
        return;
    }
    if let Some(doc) = app.state.get_mut(index).and_then(|s| s.edit.editor.as_mut()) {
        doc.move_caret(sel_start, false);
        if sel_end > sel_start {
            doc.move_caret(sel_end, true);
        }
    }
    app.note_edit_changed(index);
    lsp.snippet = snippet;
    if let Some(command) = &item.command {
        send_command(app, lsp, &ctx.path, command);
    }
}

pub(super) fn send_command(
    app: &mut App, lsp: &mut LspSession, path: &std::path::Path, command: &Value,
) {
    let Some(name) = command.get("command").and_then(Value::as_str) else { return };
    let root = super::super::config::project_root(path);
    let Some(language) = super::super::config::language_of(path) else { return };
    let Some(index) = app
        .lsp
        .clients
        .iter()
        .position(|c| c.root == root && c.language == language && c.initialized)
    else {
        app.lsp.say(t("lsp-notice-no-server"), false);
        return;
    };
    let arguments = command.get("arguments").cloned().unwrap_or_else(|| serde_json::json!([]));
    let params = serde_json::json!({"command": name, "arguments": arguments});
    let owner = lsp.id;
    app.lsp.clients[index].request_for("workspace/executeCommand", params, path, owner);
}
