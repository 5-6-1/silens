//! Reading a server's rename answer for the live editor.
//!
//! The probe uses one replacement for every occurrence. Its ranges become the editor's linked
//! cursors in the active file; the typed name then replaces that placeholder in the batch that
//! is kept for confirmation.

use super::friendly_canonical;
use super::parse_targets;
use crate::lsp::edit::byte_edits;
use serde_json::{Value, json};
use std::path::Path;

/// A symbol imported without an alias can be renamed locally by rust-analyzer: it inserts
/// ` as probe` and changes the uses, leaving the declaration untouched. The replacement use
/// is a better anchor for a second probe, which gives the whole-symbol rename the reader meant.
pub(crate) fn whole_symbol_probe(edit: &Value, placeholder: &str) -> Option<Value> {
    let mut alias = false;
    let mut anchor = None;
    for target in parse_targets(edit).ok()? {
        for edit in target.edits {
            let Some(new_text) = edit.get("newText").and_then(Value::as_str) else { continue };
            let range = edit.get("range")?;
            let start = range.get("start")?.clone();
            let end = range.get("end")?.clone();
            if start == end
                && new_text.strip_prefix(" as ").is_some_and(|name| name.contains(placeholder))
            {
                alias = true;
            } else if new_text == placeholder && start != end && anchor.is_none() {
                anchor = Some(start);
            }
        }
    }
    alias
        .then_some(anchor)
        .flatten()
        .map(|position| json!({"position": position, "newName": placeholder}))
}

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

#[cfg(test)]
mod tests {
    use super::whole_symbol_probe;
    use serde_json::json;

    #[test]
    fn import_local_alias_answer_is_retargeted_to_a_real_symbol_use() {
        let probe = "silensRenameProbe0";
        let edit = json!({
            "documentChanges": [{
                "textDocument": {"uri": "file:///project/main.rs", "version": 1},
                "edits": [
                    {
                        "range": {
                            "start": {"line": 2, "character": 17},
                            "end": {"line": 2, "character": 17}
                        },
                        "newText": format!(" as {probe}")
                    },
                    {
                        "range": {
                            "start": {"line": 5, "character": 17},
                            "end": {"line": 5, "character": 23}
                        },
                        "newText": probe
                    }
                ]
            }]
        });
        assert_eq!(
            whole_symbol_probe(&edit, probe),
            Some(json!({
                "position": {"line": 5, "character": 17},
                "newName": probe
            }))
        );
    }

    #[test]
    fn whole_symbol_probe_leaves_explicit_alias_and_ordinary_renames_alone() {
        let probe = "silensRenameProbe0";
        let ordinary = json!({
            "changes": {
                "file:///project/main.rs": [{
                    "range": {
                        "start": {"line": 1, "character": 11},
                        "end": {"line": 1, "character": 17}
                    },
                    "newText": probe
                }]
            }
        });
        assert_eq!(whole_symbol_probe(&ordinary, probe), None);
        let explicit_alias = json!({
            "changes": {
                "file:///project/main.rs": [{
                    "range": {
                        "start": {"line": 1, "character": 24},
                        "end": {"line": 1, "character": 25}
                    },
                    "newText": probe
                }]
            }
        });
        assert_eq!(whole_symbol_probe(&explicit_alias, probe), None);
    }
}
