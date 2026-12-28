//! Merging pushed compiler reports with pulled semantic diagnostics.

use super::super::transport::Pending;
use super::super::{LspHost, client, documents, query};
use crate::App;
use serde_json::{Value, json};

pub(crate) fn publish(host: &mut LspHost, index: usize, params: &Value, app: &App, is_pull: bool) {
    let Some(path) = params.get("uri").and_then(Value::as_str).and_then(client::path_from_uri)
    else {
        return;
    };
    let version = params.get("version").and_then(Value::as_i64);
    if let Some(sync) = host.clients[index].docs.get(&path)
        && !describes_current(sync, version)
    {
        return;
    }
    // Byte spans describe the text the server just analysed, not a newer in-memory buffer.
    let text = tab_text(app, &path);
    let list: Vec<documents::Diagnostic> = params
        .get("diagnostics")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| documents::Diagnostic::from_lsp(item, text.as_deref()))
                .take(super::super::DIAGNOSTIC_LIMIT)
                .collect()
        })
        .unwrap_or_default();
    let list = if host.clients[index].pull_diagnostics {
        let existing = host.diagnostics.remove(&path).unwrap_or_default();
        merge_reports(existing, list, is_pull)
    } else {
        list
    };
    if list.is_empty() {
        host.diagnostics.remove(&path);
    } else {
        host.diagnostics.insert(path, list);
    }
}

/// A server with pull diagnostics asks us to fetch fresh reports after background work.
pub(crate) fn refresh(host: &mut LspHost, index: usize) {
    if !host.clients[index].pull_diagnostics {
        return;
    }
    let paths: Vec<_> = host.clients[index].docs.keys().cloned().collect();
    for path in paths {
        let uri = client::uri(&path);
        host.clients[index].request(
            "textDocument/diagnostic",
            json!({"textDocument": {"uri": uri}}),
            &path,
        );
    }
}

/// Apply a full pull report, but only while it still describes the editor's current text.
pub(crate) fn pulled(
    host: &mut LspHost, index: usize, pending: &Pending, result: &Value, app: &App,
) {
    let Some(items) = full_report(result) else { return };
    let Some(sync) = host.clients[index].docs.get(&pending.path) else { return };
    if !pull_matches(sync, pending.hash) {
        return;
    }
    let params = json!({
        "uri": client::uri(&pending.path),
        "version": sync.version,
        "diagnostics": items,
    });
    publish(host, index, &params, app, true);
}

/// Rust-analyzer pushes rustc/flycheck reports but only returns semantic diagnostics on pull.
pub(crate) fn merge_reports(
    existing: Vec<documents::Diagnostic>, incoming: Vec<documents::Diagnostic>, is_pull: bool,
) -> Vec<documents::Diagnostic> {
    let mut list: Vec<_> = existing
        .into_iter()
        .filter(|diagnostic| (diagnostic.source == "rust-analyzer") != is_pull)
        .collect();
    list.extend(incoming);
    list.truncate(super::super::DIAGNOSTIC_LIMIT);
    list
}

pub(crate) fn full_report(result: &Value) -> Option<Vec<Value>> {
    (result.get("kind").and_then(Value::as_str) == Some("full"))
        .then(|| result.get("items").and_then(Value::as_array).cloned().unwrap_or_default())
}

pub(crate) fn pull_matches(sync: &client::DocumentSync, hash: Option<u64>) -> bool {
    sync.clean && hash == Some(sync.hash)
}

/// A published diagnostic list is usable only for the exact text currently in the editor.
pub(crate) fn describes_current(sync: &client::DocumentSync, version: Option<i64>) -> bool {
    sync.clean && version.is_none_or(|version| version == sync.version)
}

pub(crate) fn tab_text(app: &App, path: &std::path::Path) -> Option<String> {
    (0..app.tabs.len())
        .find(|&i| app.file_path_of(i).as_deref() == Some(path))
        .and_then(|i| query::text_of(app, i))
}
