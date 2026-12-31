//! Code actions: direct edits, lazily resolved actions and server-side commands.

use super::{LspHost, LspSession, Popup, PopupItem, PopupKind, edit, workspace_edit};
use crate::App;
use crate::i18n::t;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::Path;

pub(super) fn actions(host: &mut LspHost, session: &mut LspSession, result: &Value, path: &Path) {
    let mut items = Vec::new();
    if let Some(list) = result.as_array() {
        for action in list.iter().take(50) {
            let Some(label) = action.get("title").and_then(Value::as_str) else { continue };
            if action.get("disabled").is_some_and(|disabled| !disabled.is_null()) {
                continue;
            }
            let edit = action.get("edit").filter(|e| !e.is_null()).cloned();
            let command = action.get("command").filter(|c| !c.is_null()).cloned();
            let resolve = if edit.is_none()
                && command.is_none()
                && action.get("data").is_some_and(|data| !data.is_null())
            {
                Some(action.clone())
            } else {
                None
            };
            if edit.is_some() || command.is_some() || resolve.is_some() {
                items.push(PopupItem {
                    label: label.to_owned(),
                    detail: action.get("kind").and_then(Value::as_str).unwrap_or("").to_owned(),
                    insert: String::new(),
                    target: None,
                    edit,
                    resolve,
                    command,
                    range: None,
                    ..Default::default()
                });
            }
        }
    }
    if items.is_empty() {
        host.say(t("lsp-notice-no-actions"), false);
    } else {
        session.popup = Some(Popup {
            kind: PopupKind::Actions,
            items,
            candidates: Vec::new(),
            query: String::new(),
            text: String::new(),
            selected: 0,
            title: String::new(),
            automatic: false,
            origin: Some(path.to_path_buf()),
        });
    }
}

/// A lazily resolved code action: put its edit straight into the documents, or run its command.
pub(super) fn finish_action(
    host: &mut LspHost, session: &mut LspSession, app: &mut App, action: &Value,
    versions: &HashMap<std::path::PathBuf, i64>,
) {
    if let Some(edit) = action.get("edit").filter(|edit| !edit.is_null()) {
        match workspace_edit::plan_with_snapshot(app, edit, &host.clients, versions) {
            Ok(plan) if plan.is_empty() => host.say(t("lsp-notice-no-changes"), false),
            Ok(plan) => apply_plan(host, app, plan),
            Err(error) => host.say(error, true),
        }
    } else if let Some(command) = action.get("command").filter(|command| !command.is_null()) {
        run_command(host, session, app, command);
    } else {
        host.say(t("lsp-notice-action-made-no-edit"), false);
    }
}

fn apply_plan(host: &mut LspHost, app: &mut App, plan: workspace_edit::EditPlan) {
    match plan.apply_in_host(app, host) {
        Ok(true) => host.say(t("lsp-notice-applied"), false),
        Ok(false) => host.say(t("lsp-notice-no-changes"), false),
        Err(error) => host.say(error, true),
    }
}

/// Send `workspace/executeCommand` while `tick` holds the language host outside `app`.
fn run_command(host: &mut LspHost, session: &mut LspSession, app: &mut App, command: &Value) {
    let Some(ctx) = edit::context_with(app, &host.clients) else {
        host.say(t("lsp-notice-no-server"), false);
        return;
    };
    let Some(name) = command.get("command").and_then(Value::as_str) else {
        host.say(t("lsp-notice-command-no-name"), true);
        return;
    };
    let arguments = command.get("arguments").cloned().unwrap_or_else(|| json!([]));
    let params = json!({"command": name, "arguments": arguments});
    host.clients[ctx.client].request_for("workspace/executeCommand", params, &ctx.path, session.id);
}
