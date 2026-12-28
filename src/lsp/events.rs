//! Dispatch server messages into diagnostics, popups and document edits.

use super::events_actions::{actions, finish_action};
#[path = "events_diagnostics.rs"]
mod events_diagnostics;
#[path = "events_progress.rs"]
mod events_progress;
#[path = "events_replies.rs"]
mod events_replies;
use super::transport::{HoverOrigin, Pending};
use super::{LspHost, Popup, PopupKind, client, documents, edit, features, query};
use crate::App;
use crate::i18n::t;
#[cfg(test)]
pub(crate) use events_diagnostics::{describes_current, full_report, merge_reports, pull_matches};
use events_diagnostics::{pulled, tab_text};
use events_progress::progress;
use events_replies::{completion, locations, resolved};
use serde_json::{Value, json};

pub(crate) fn handle(host: &mut LspHost, index: usize, message: Value, app: &mut App) {
    let Some(method) = message.get("method").and_then(Value::as_str).map(str::to_owned) else {
        response(host, index, &message, app);
        return;
    };
    let params = message.get("params").cloned().unwrap_or(Value::Null);
    if let Some(id) = message.get("id").cloned() {
        let result = match method.as_str() {
            "workspace/configuration" => {
                let count = params.get("items").and_then(Value::as_array).map_or(0, Vec::len);
                Value::Array(vec![Value::Null; count])
            }
            "workspace/applyEdit" => {
                let outcome = params.get("edit").map_or(Ok(false), |e| {
                    edit::apply_workspace_edit_with_clients(app, e, &host.clients)
                });
                match outcome {
                    Ok(changed) => json!({"applied": changed}),
                    Err(error) => {
                        host.say(error.clone(), true);
                        json!({"applied": false, "failureReason": error})
                    }
                }
            }
            _ => Value::Null,
        };
        let reply = json!({"jsonrpc": "2.0", "id": id, "result": result});
        let _ = host.clients[index].transport.tx.send(reply);
        if method == "workspace/diagnostic/refresh" {
            events_diagnostics::refresh(host, index);
        }
        if method == "workspace/semanticTokens/refresh" {
            host.refresh_semantic();
        }
        return;
    }
    match method.as_str() {
        "textDocument/publishDiagnostics" => {
            events_diagnostics::publish(host, index, &params, app, false)
        }
        "$/progress" => progress(host, index, &params),
        "window/showMessage" => {
            let text = params.get("message").and_then(Value::as_str).unwrap_or("").to_owned();
            let error = params.get("type").and_then(Value::as_u64) == Some(1);
            host.say(text, error);
        }
        "window/logMessage" | "window/showMessageRequest" => {
            if let Some(text) = params.get("message").and_then(Value::as_str) {
                host.log_line(format!("{}: {text}", host.clients[index].command));
            }
        }
        _ => {}
    }
}

/// JSON-RPC errors that mean "this answer was overtaken by an edit", not a broken server.
fn transient(code: Option<i64>) -> bool {
    matches!(code, Some(-32802..=-32800))
}

/// True while the requesting document still holds the text that prompted the request.
fn fresh(app: &App, pending: &Pending) -> bool {
    let Some(expected) = pending.hash else { return true };
    (0..app.tabs.len())
        .find(|&i| app.file_path_of(i).as_deref() == Some(pending.path.as_path()))
        .and_then(|i| app.state.get(i)?.edit.editor.as_ref())
        .is_some_and(|doc| query::hash_text(&doc.text()) == expected)
}

fn response(host: &mut LspHost, index: usize, message: &Value, app: &mut App) {
    let Some(id) = message.get("id").and_then(Value::as_i64) else { return };
    let Some(pending) = host.clients[index].pending.remove(&id) else { return };
    let pointer_hover = matches!(pending.hover, Some(HoverOrigin::Pointer { .. }));
    if let Some(error) = message.get("error") {
        if pending.method == "textDocument/rename" {
            super::rename::response_failed(host, id);
        }
        if transient(error.get("code").and_then(Value::as_i64)) {
            // The answer describes an older text. For hints, let the next tick ask again for
            // the revision the reader actually stopped on.
            if pending.method == "textDocument/inlayHint" {
                host.inlay_at.remove(&pending.path);
            }
            return;
        }
        if pending.method == "textDocument/semanticTokens/full" {
            // Colour is an enhancement: an unsupported or failed request quietly keeps syntax.
            return;
        }
        if pointer_hover {
            // Resting the mouse is not a command the reader issued: a server that cannot answer
            // for this word simply gets no card, not a red notice over the document.
            return;
        }
        let fallback = t("lsp-notice-request-failed");
        let text = error.get("message").and_then(Value::as_str).unwrap_or(&fallback);
        host.say(format!("{}: {text}", pending.method.trim_start_matches("textDocument/")), true);
        if pending.method == "initialize" {
            host.clients[index].status = client::Status::Failed;
            host.clients[index].message = text.to_owned();
        }
        return;
    }
    let result = message.get("result").cloned().unwrap_or(Value::Null);
    let method = pending.method.as_str();
    if matches!(
        method,
        "textDocument/completion"
            | "textDocument/hover"
            | "textDocument/signatureHelp"
            | "textDocument/rename"
            | "textDocument/inlayHint"
    ) && !fresh(app, &pending)
    {
        if method == "textDocument/rename" {
            super::rename::response_failed(host, id);
            host.say(t("lsp-notice-stale"), true);
        }
        return;
    }
    match method {
        "initialize" => {
            let capabilities = result.get("capabilities").cloned().unwrap_or(Value::Null);
            let client = &mut host.clients[index];
            let has = |key: &str| {
                capabilities.get(key).is_some_and(|v| !v.is_null() && v != &Value::Bool(false))
            };
            client.pull_diagnostics = has("diagnosticProvider");
            client.inlay_hints = has("inlayHintProvider");
            client.resolve_inlay = capabilities
                .get("inlayHintProvider")
                .and_then(|v| v.get("resolveProvider"))
                .and_then(Value::as_bool)
                .unwrap_or(false);
            client.signature_help = has("signatureHelpProvider");
            client.range_formatting = has("documentRangeFormattingProvider");
            client.resolve_completion = capabilities
                .get("completionProvider")
                .and_then(|v| v.get("resolveProvider"))
                .and_then(Value::as_bool)
                .unwrap_or(false);
            client.semantic_legend =
                if super::semantic::is_rust_analyzer(&client.language, &client.command) {
                    super::semantic::legend(&capabilities).unwrap_or_default()
                } else {
                    Vec::new()
                };
            client.semantic_tokens = !client.semantic_legend.is_empty();
            client.on_type_triggers.clear();
            if let Some(on_type) = capabilities.get("documentOnTypeFormattingProvider") {
                if let Some(first) = on_type.get("firstTriggerCharacter").and_then(Value::as_str) {
                    client.on_type_triggers.push(first.to_owned());
                }
                if let Some(more) = on_type.get("moreTriggerCharacter").and_then(Value::as_array) {
                    client
                        .on_type_triggers
                        .extend(more.iter().filter_map(Value::as_str).map(str::to_owned));
                }
            }
            client.initialized = true;
            client.status = client::Status::Ready;
            client.notify("initialized", json!({}));
        }
        "textDocument/semanticTokens/full" => {
            let Some(sync) = host.clients[index].docs.get(&pending.path) else { return };
            // `docs` is the text last handed to the server, updated even before the first
            // frame builds the viewer's editor; its clean revision is the authority here.
            if !events_diagnostics::pull_matches(sync, pending.hash) {
                return;
            }
            let Some(data) = result
                .get("data")
                .and_then(Value::as_array)
                .map(|values| values.iter().filter_map(Value::as_u64).collect::<Vec<_>>())
            else {
                return;
            };
            if data.len() != result["data"].as_array().map_or(0, Vec::len) {
                return;
            }
            let data: Option<Vec<u32>> =
                data.into_iter().map(|value| u32::try_from(value).ok()).collect();
            let Some(data) = data else { return };
            let spans = super::semantic::decode(
                &data,
                &sync.sent_text,
                &host.clients[index].semantic_legend,
            );
            host.semantic.insert(
                pending.path.clone(),
                std::sync::Arc::new(super::semantic::SemanticOverlay { spans }),
            );
        }
        "textDocument/hover" => {
            if pointer_hover && host.pointer_hover_wanted(&pending).is_none() {
                return;
            }
            if pointer_hover && !host.show_pointer_hover(&pending) {
                return;
            }
            if !pointer_hover {
                host.hover_active = None;
                host.hover_anchor = None;
                host.hover_scroll_fresh = true;
            }
            let text = documents::hover_content(&result).markdown;
            if text.trim().is_empty() {
                if pointer_hover {
                    host.hide_pointer_hover();
                } else {
                    host.say(t("lsp-notice-no-hover"), false);
                }
            } else {
                host.popup = Some(Popup {
                    kind: PopupKind::Hover,
                    items: Vec::new(),
                    text,
                    selected: 0,
                    origin: Some(pending.path),
                });
            }
        }
        "textDocument/completion" => completion(host, index, app, &result, &pending.path),
        "textDocument/diagnostic" => pulled(host, index, &pending, &result, app),
        "completionItem/resolve" => resolved(host, &result),
        "textDocument/signatureHelp" => {
            host.signature = features::signature_help(&result);
        }
        "textDocument/definition"
        | "textDocument/declaration"
        | "textDocument/typeDefinition"
        | "textDocument/implementation"
        | "textDocument/references" => {
            let items = locations(app, &result, &pending.path);
            if items.is_empty() {
                let key = match method {
                    "textDocument/references" => "lsp-notice-no-references",
                    "textDocument/implementation" => "lsp-notice-no-implementations",
                    "textDocument/typeDefinition" => "lsp-notice-no-type-definition",
                    _ => "lsp-notice-no-definition",
                };
                host.say(t(key), false);
            } else if items.len() == 1 && method != "textDocument/references" {
                if let Some((path, from, to)) = items[0].target.clone()
                    && edit::jump(app, &path, from)
                    && let Some(doc) =
                        app.state.get_mut(app.active).and_then(|s| s.edit.editor.as_mut())
                    && to > from
                {
                    doc.move_caret(to, true);
                }
            } else {
                host.popup = Some(Popup {
                    kind: PopupKind::Locations,
                    items,
                    text: String::new(),
                    selected: 0,
                    origin: Some(pending.path),
                });
            }
        }
        "textDocument/formatting"
        | "textDocument/rangeFormatting"
        | "textDocument/onTypeFormatting" => {
            let edits = result.as_array().cloned().unwrap_or_default();
            if edits.is_empty() {
                if method != "textDocument/onTypeFormatting" {
                    host.say(t("lsp-notice-already-formatted"), false);
                }
            } else {
                let tab = (0..app.tabs.len())
                    .find(|&i| app.file_path_of(i).as_deref() == Some(pending.path.as_path()));
                let outcome = match tab {
                    Some(index) => edit::apply_to_tab(app, index, &edits),
                    None => Err(t("lsp-notice-tab-closed")),
                };
                if method != "textDocument/onTypeFormatting" {
                    match outcome {
                        Ok(changed) => host.say(
                            t(if changed {
                                "lsp-notice-formatted"
                            } else {
                                "lsp-notice-already-formatted"
                            }),
                            false,
                        ),
                        Err(error) => host.say(error, true),
                    }
                }
            }
        }
        "textDocument/rename" => {
            super::rename::probe_response(host, id, &pending, &result, app);
        }
        "textDocument/inlayHint" => {
            if !host.config.enabled || !host.config.inlay_hints {
                return;
            }
            if let Some(text) = tab_text(app, &pending.path) {
                let hints = features::inlay_hints(&result, &text);
                if hints.is_empty() {
                    host.inlay.remove(&pending.path);
                } else {
                    host.inlay.insert(pending.path, hints);
                }
            }
        }
        "textDocument/codeAction" => actions(host, &result, &pending.path),
        "codeAction/resolve" => finish_action(host, app, &result, &pending.versions),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::transient;

    #[test]
    fn overtaken_answers_are_not_reported_as_server_failures() {
        for code in [-32800, -32801, -32802] {
            assert!(transient(Some(code)));
        }
        assert!(!transient(Some(-32601)));
        assert!(!transient(None));
    }
}
