//! Reading a server's rename answer for the live editor.
//!
//! The probe uses one replacement for every occurrence. Its ranges become the editor's linked
//! cursors in the active file; the typed name then replaces that placeholder in the batch that
//! is kept for confirmation.

use super::friendly_canonical;
use super::parse_targets;
use crate::lsp::edit::byte_edits;
use serde_json::Value;
use std::path::Path;

/// Byte spans of a rename in one file, converted from the server's UTF-16 ranges.
///
/// Only the file being edited live is inspected; any other files are left to the plan that is
/// applied after the user confirms. Overlapping spans or invalid ranges reject the whole answer.
pub(crate) fn rename_sites(
    edit: &Value, active: &Path, text: &str,
) -> Result<Vec<(usize, usize)>, String> {
    let active = friendly_canonical(active);
    let mut edits: Vec<Value> = Vec::new();
    for target in parse_targets(edit)? {
        if friendly_canonical(&target.path) == active {
            edits.extend(target.edits);
        }
    }
    let mut sites: Vec<(usize, usize)> = byte_edits(text, &edits)?
        .into_iter()
        .map(|(from, to, _)| (from, to))
        .filter(|(from, to)| from < to)
        .collect();
    sites.sort_unstable();
    if sites.iter().any(|(from, to)| *from > *to || *to > text.len())
        || sites.windows(2).any(|pair| pair[0].1 > pair[1].0)
    {
        return Err("overlapping rename edits; nothing was changed".to_owned());
    }
    Ok(sites)
}

/// Replace the placeholder new name in every text edit with what the user actually typed.
///
/// Servers may return the bare name or a qualified form that contains it. The active file's
/// response is checked against the live text before this runs, so the placeholder is unique.
pub(crate) fn rewrite_new_text(edit: &Value, placeholder: &str, typed: &str) -> Value {
    let mut out = edit.clone();
    if let Some(changes) = out.get_mut("documentChanges").and_then(Value::as_array_mut) {
        for change in changes {
            if let Some(edits) = change.get_mut("edits").and_then(Value::as_array_mut) {
                rewrite_edit_list(edits, placeholder, typed);
            }
        }
    }
    if let Some(changes) = out.get_mut("changes").and_then(Value::as_object_mut) {
        for edits in changes.values_mut() {
            if let Some(list) = edits.as_array_mut() {
                rewrite_edit_list(list, placeholder, typed);
            }
        }
    }
    out
}

fn rewrite_edit_list(edits: &mut [Value], placeholder: &str, typed: &str) {
    for edit in edits {
        if let Some(text) = edit.get("newText").and_then(Value::as_str) {
            let next = if text == placeholder {
                typed.to_owned()
            } else if text.contains(placeholder) {
                text.replace(placeholder, typed)
            } else {
                continue;
            };
            edit["newText"] = Value::String(next);
        }
    }
}
