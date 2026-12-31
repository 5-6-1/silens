//! Shaping completion lists, resolved items and navigation targets from server replies.

use super::super::{LspHost, LspSession, Popup, PopupItem, PopupKind, documents, edit, features};
use crate::App;
use crate::i18n::t;
use serde_json::{Value, json};

pub(super) fn completion(
    host: &mut LspHost, session: &mut LspSession, index: usize, app: &mut App, result: &Value,
    origin: &std::path::Path, automatic: bool,
) {
    let mut list = documents::completions(result);
    if list.is_empty() {
        if !automatic {
            host.say(t("lsp-notice-no-completions"), false);
        }
        return;
    }
    list.sort_by(|a, b| {
        a.sort_text
            .as_deref()
            .unwrap_or(&a.label)
            .cmp(b.sort_text.as_deref().unwrap_or(&b.label))
            .then_with(|| a.label.cmp(&b.label))
    });
    let Some(ctx) = edit::context_with(app, &host.clients) else { return };
    if ctx.path != origin {
        return;
    }
    let before = &ctx.text[..ctx.caret];
    let start = before
        .char_indices()
        .rev()
        .take_while(|(_, ch)| ch.is_alphanumeric() || *ch == '_')
        .last()
        .map_or(ctx.caret, |(at, _)| at);
    let fallback = (start, ctx.caret);
    let resolve = host.clients[index].resolve_completion;
    let items = list
        .into_iter()
        .map(|c| {
            let range = c.replace.map(|(from, to)| {
                let from = documents::offset_at(&ctx.text, from.0, from.1);
                let to = documents::offset_at(&ctx.text, to.0, to.1).max(from);
                documents::completion_range(&ctx.text, from, to)
            });
            let snippet = features::expand_completion(&c.insert, c.insert_format);
            PopupItem {
                label: c.label,
                detail: c.detail,
                label_detail: c.label_detail,
                label_description: c.label_description,
                insert: snippet.text,
                range: Some(range.unwrap_or(fallback)),
                documentation: c.documentation,
                additional_edits: c.additional_edits,
                selection: snippet.selection,
                tab_stops: snippet.stops,
                command: c.command,
                resolve: Some(c.raw),
                resolved: !resolve,
                ..Default::default()
            }
        })
        .collect();
    let query = ctx.text[start..ctx.caret].to_owned();
    let mut popup = Popup::completion(items, ctx.path, query, automatic);
    // A manual request opens the server list as returned. An automatic one was prompted by an
    // already typed prefix, so the initial view must agree with the editor's local filter.
    if automatic && !popup.type_completion("") {
        return;
    }
    session.popup = Some(popup);
}

/// Merge lazily resolved documentation, edits and insertion text into the open list.
pub(super) fn resolved(session: &mut LspSession, result: &Value) {
    let list = documents::completions(&Value::Array(vec![result.clone()]));
    let Some(done) = list.first() else { return };
    let snippet = features::expand_completion(&done.insert, done.insert_format);
    let Some(popup) = session.popup.as_mut().filter(|p| matches!(p.kind, PopupKind::Completion))
    else {
        return;
    };
    let label = done.label.clone();
    for item in popup.items.iter_mut().chain(popup.candidates.iter_mut()) {
        if item.label != label {
            continue;
        }
        item.resolved = true;
        if !done.documentation.is_empty() {
            item.documentation = done.documentation.clone();
        }
        if !done.detail.is_empty() {
            item.detail = done.detail.clone();
        }
        if !done.label_detail.is_empty() {
            item.label_detail = done.label_detail.clone();
        }
        if !done.label_description.is_empty() {
            item.label_description = done.label_description.clone();
        }
        if !done.additional_edits.is_empty() {
            item.additional_edits = done.additional_edits.clone();
        }
        if done.command.is_some() {
            item.command = done.command.clone();
        }
        item.insert = snippet.text.clone();
        item.selection = snippet.selection;
        item.tab_stops = snippet.stops.clone();
    }
}

pub(super) fn locations(app: &mut App, result: &Value, origin: &std::path::Path) -> Vec<PopupItem> {
    let raw: Vec<&Value> = match result {
        Value::Array(items) => items.iter().collect(),
        Value::Object(_) if result.get("uri").is_some() || result.get("targetUri").is_some() => {
            vec![result]
        }
        Value::Object(map) => map
            .get("result")
            .and_then(Value::as_array)
            .map(|v| v.iter().collect())
            .unwrap_or_default(),
        _ => Vec::new(),
    };
    let mut out = Vec::new();
    for item in raw.into_iter().take(100) {
        // LocationLink spells its selection range differently from Location.
        let location = if item.get("range").is_some() {
            item.clone()
        } else if let (Some(uri), Some(range)) = (
            item.get("targetUri"),
            item.get("targetSelectionRange").or_else(|| item.get("targetRange")),
        ) {
            json!({"uri": uri, "range": range})
        } else {
            continue;
        };
        if let Some((target, from, to)) = edit::apply_locations(app, origin, &location) {
            let line = location
                .get("range")
                .and_then(|r| r.get("start"))
                .and_then(|s| s.get("line"))
                .and_then(Value::as_u64)
                .unwrap_or(0)
                + 1;
            let name =
                target.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            out.push(PopupItem {
                label: format!(
                    "{}:{line}",
                    if name.is_empty() { target.display().to_string() } else { name }
                ),
                detail: target.display().to_string(),
                target: Some((target, from, to)),
                ..Default::default()
            });
        }
    }
    out
}
