//! Formatting replies: restrict to the selection, apply to the open tab, report the outcome.

use crate::App;
use crate::i18n::t;
use crate::lsp::formatting;
use crate::lsp::transport::Pending;
use crate::lsp::{LspHost, edit};
use serde_json::Value;

pub(super) fn response(host: &mut LspHost, pending: &Pending, result: &Value, app: &mut App) {
    let method = pending.method.as_str();
    let mut edits = result.as_array().cloned().unwrap_or_default();
    if let Some(selection) = pending.format_range
        && !edits.is_empty()
    {
        let Some(text) = super::events_diagnostics::tab_text(app, &pending.path) else { return };
        match formatting::restrict_edits(&text, &edits, selection) {
            Ok(kept) => edits = kept,
            Err(error) => {
                host.say(error, true);
                return;
            }
        }
    }
    if edits.is_empty() {
        if method != "textDocument/onTypeFormatting" {
            host.say(t("lsp-notice-already-formatted"), false);
        }
        return;
    }
    let tab = (0..app.tabs.len())
        .find(|&i| app.file_path_of(i).as_deref() == Some(pending.path.as_path()));
    let outcome = match tab {
        Some(index) => edit::apply_to_tab(app, index, &edits),
        None => Err(t("lsp-notice-tab-closed")),
    };
    if method != "textDocument/onTypeFormatting" {
        match outcome {
            Ok(changed) => host.say(
                t(if changed { "lsp-notice-formatted" } else { "lsp-notice-already-formatted" }),
                false,
            ),
            Err(error) => host.say(error, true),
        }
    }
}
