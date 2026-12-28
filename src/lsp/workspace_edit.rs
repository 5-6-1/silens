//! Applying a server's `WorkspaceEdit` inside the projects the reader trusted.
//!
//! Open tabs change in memory (one undo step per batch); closed UTF-8 files are written
//! atomically after every target has been checked. Nothing outside a running server's root is
//! touched, and a stale version or overlapping range rejects the whole batch.

use super::client::{Client, path_from_uri};
use super::config::friendly_canonical;
use super::edit::byte_edits;
use crate::App;
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

type Versions = HashMap<PathBuf, i64>;
type ByteEdit = (usize, usize, String);

struct Target {
    path: PathBuf,
    edits: Vec<Value>,
    version: Option<i64>,
}

#[derive(Debug)]
enum Change {
    Open { index: usize, path: PathBuf, edits: Vec<ByteEdit>, before: String, after: String },
    Disk { path: PathBuf, original: Vec<u8>, new: Vec<u8> },
}

/// A validated workspace edit, shown to the reader before any file or tab is changed.
#[derive(Debug)]
pub(crate) struct EditPlan {
    changes: Vec<Change>,
}

/// A workspace edit that reached its files, kept so undo and redo can move the whole batch.
#[derive(Debug)]
pub(crate) struct AppliedEdit {
    changes: Vec<Change>,
}

pub(crate) enum HistoryResult {
    NotApplicable,
    Applied,
    Blocked(String),
}

#[path = "workspace_history.rs"]
mod history;
pub(crate) use history::{modal_history, publish_history_claims, step_history, take_modal_history};
use history::{plural, short};

impl EditPlan {
    pub(crate) fn is_empty(&self) -> bool {
        self.changes.is_empty()
    }

    /// One human-readable line per affected file, with the exact replacement preview.
    pub(crate) fn summary(&self) -> Vec<String> {
        self.changes
            .iter()
            .map(|change| match change {
                Change::Open { path, edits, before, after, .. } => {
                    format!(
                        "{}  ({} edit{})\n  {} → {}",
                        path.display(),
                        edits.len(),
                        plural(edits.len()),
                        short(before),
                        short(after)
                    )
                }
                Change::Disk { path, original, new } => {
                    let before = String::from_utf8_lossy(original);
                    let after = String::from_utf8_lossy(new);
                    format!(
                        "{}  (1 edit)\n  {} → {}",
                        path.display(),
                        short(&before),
                        short(&after)
                    )
                }
            })
            .collect()
    }

    pub(crate) fn apply(self, app: &mut App) -> Result<bool, String> {
        let (changed, record) = self.apply_recording(app)?;
        if let Some(record) = record {
            app.lsp.workspace_undo.push(record);
            app.lsp.workspace_redo.clear();
        }
        Ok(changed)
    }

    fn apply_recording(self, app: &mut App) -> Result<(bool, Option<AppliedEdit>), String> {
        let changes = self.changes;
        if changes.is_empty() {
            return Ok((false, None));
        }
        let mut written: Vec<(PathBuf, Vec<u8>)> = Vec::new();
        for change in &changes {
            if let Change::Disk { path, new, .. } = change
                && let Err(error) = crate::app::edit::atomic::write_atomically(path, new)
            {
                let restored = rollback(&written);
                let tail = if restored {
                    "earlier files were restored"
                } else {
                    "not every earlier file could be restored"
                };
                return Err(format!("cannot write {}: {error}; {tail}", path.display()));
            }
            if let Change::Disk { path, original, .. } = change {
                written.push((path.clone(), original.clone()));
            }
        }
        let mut changed = !written.is_empty();
        for change in &changes {
            if let Change::Open { index, path, edits, .. } = change {
                let applied = app
                    .state
                    .get_mut(*index)
                    .and_then(|state| state.edit.editor.as_mut())
                    .is_some_and(|doc| doc.apply_lsp_edits(edits));
                if !applied {
                    let restored = rollback(&written);
                    let tail = if restored {
                        "files on disk were restored"
                    } else {
                        "not every file on disk could be restored"
                    };
                    return Err(format!("cannot apply edits to {}; {tail}", path.display()));
                }
                app.note_edit_changed(*index);
                changed = true;
            }
        }
        Ok((changed, changed.then_some(AppliedEdit { changes })))
    }
}

pub(crate) fn apply_workspace_edit_with_clients(
    app: &mut App, edit: &Value, clients: &[Client],
) -> Result<bool, String> {
    apply_against(app, edit, &current_versions(clients), &roots(clients))
}

/// Validate a server edit without applying it. The plan is later applied as one transaction.
pub(crate) fn plan_with_clients(
    app: &App, edit: &Value, clients: &[Client],
) -> Result<EditPlan, String> {
    plan_against(app, edit, &current_versions(clients), &roots(clients), None)
}

/// Plan against the document versions recorded when the request was sent.
pub(crate) fn plan_with_snapshot(
    app: &App, edit: &Value, clients: &[Client], versions: &std::collections::HashMap<PathBuf, i64>,
) -> Result<EditPlan, String> {
    plan_against(app, edit, versions, &roots(clients), None)
}

/// Plan the other files of an edit whose first file is already being changed live.
pub(crate) fn plan_excluding_with_snapshot(
    app: &App, edit: &Value, clients: &[Client],
    versions: &std::collections::HashMap<PathBuf, i64>, exclude: &Path,
) -> Result<EditPlan, String> {
    let excluded = friendly_canonical(exclude);
    plan_against(app, edit, versions, &roots(clients), Some(&excluded))
}

fn current_versions(clients: &[Client]) -> Versions {
    clients
        .iter()
        .flat_map(|client| {
            client.docs.iter().map(|(path, sync)| (friendly_canonical(path), sync.version))
        })
        .collect()
}

fn roots(clients: &[Client]) -> Vec<PathBuf> {
    clients.iter().map(|client| friendly_canonical(&client.root)).collect()
}

fn apply_against(
    app: &mut App, edit: &Value, versions: &Versions, roots: &[PathBuf],
) -> Result<bool, String> {
    plan_against(app, edit, versions, roots, None)?.apply(app)
}

fn plan_against(
    app: &App, edit: &Value, versions: &Versions, roots: &[PathBuf], exclude: Option<&PathBuf>,
) -> Result<EditPlan, String> {
    let mut grouped: Vec<Target> = Vec::new();
    for target in parse_targets(edit)? {
        let path = friendly_canonical(&target.path);
        if !roots.iter().any(|root| path.starts_with(root)) {
            return Err(format!("{} is outside this project", path.display()));
        }
        if exclude.is_some_and(|excluded| *excluded == path) {
            continue;
        }
        if let Some(existing) = grouped.iter_mut().find(|known| known.path == path) {
            if existing.version.is_some()
                && target.version.is_some()
                && existing.version != target.version
            {
                return Err(format!("stale edits for {}; try again", path.display()));
            }
            existing.version = existing.version.or(target.version);
            existing.edits.extend(target.edits);
        } else {
            grouped.push(Target { path, ..target });
        }
    }
    // Prepare every target before changing anything: one bad range or stale version rejects
    // the whole batch, so a rename never leaves half its files modified.
    let mut changes: Vec<Change> = Vec::new();
    for target in grouped {
        let path = target.path;
        if let Some(version) = target.version
            && versions.get(&path) != Some(&version)
        {
            return Err(format!("stale edits for {}; try again", path.display()));
        }
        let open = (0..app.tabs.len())
            .find(|&i| app.file_path_of(i).is_some_and(|p| friendly_canonical(&p) == path));
        if let Some(index) = open {
            let doc = app
                .state
                .get(index)
                .and_then(|state| state.edit.editor.as_ref())
                .ok_or_else(|| format!("{} has no editable text", path.display()))?;
            if doc.mapped_arc().is_some() {
                return Err(format!("{} is open read-only and cannot be edited", path.display()));
            }
            let text = doc.text().into_owned();
            let edits = convert(&path, &text, &target.edits)?;
            if apply_text(&text, &edits).is_some_and(|result| result != text) {
                let after = apply_text(&text, &edits).unwrap_or_else(|| text.clone());
                changes.push(Change::Open { index, path, edits, before: text, after });
            }
        } else {
            let original = std::fs::read(&path)
                .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
            if original.starts_with(&[0xEF, 0xBB, 0xBF]) {
                return Err(format!(
                    "{} starts with a byte-order mark; it is not edited in the background",
                    path.display()
                ));
            }
            let text = String::from_utf8(original.clone())
                .map_err(|_| format!("{} is not UTF-8 text", path.display()))?;
            let edits = convert(&path, &text, &target.edits)?;
            let new_text = apply_text(&text, &edits).ok_or_else(|| {
                format!("overlapping edits for {}; nothing changed", path.display())
            })?;
            if new_text != text {
                changes.push(Change::Disk { path, original, new: new_text.into_bytes() });
            }
        }
    }
    Ok(EditPlan { changes })
}

fn parse_targets(edit: &Value) -> Result<Vec<Target>, String> {
    let mut targets = Vec::new();
    let document_changes = edit.get("documentChanges").and_then(Value::as_array);
    if let Some(changes) = document_changes.filter(|list| !list.is_empty()) {
        // `documentChanges` takes precedence over `changes` when a server sends both.
        for change in changes {
            let Some(document) = change.get("textDocument") else {
                return Err("only text document edits are supported".to_owned());
            };
            let Some(uri) = document.get("uri").and_then(Value::as_str) else {
                return Err("text document edit without a URI".to_owned());
            };
            let path = path_from_uri(uri).ok_or("unsupported URI in workspace edit")?;
            let edits = change.get("edits").and_then(Value::as_array).cloned().unwrap_or_default();
            let version = document.get("version").and_then(Value::as_i64);
            targets.push(Target { path, edits, version });
        }
    } else if let Some(changes) = edit.get("changes").and_then(Value::as_object) {
        for (uri, edits) in changes {
            let path = path_from_uri(uri).ok_or("unsupported URI in workspace edit")?;
            targets.push(Target {
                path,
                edits: edits.as_array().cloned().unwrap_or_default(),
                version: None,
            });
        }
    }
    Ok(targets)
}

fn convert(path: &Path, text: &str, edits: &[Value]) -> Result<Vec<ByteEdit>, String> {
    byte_edits(text, edits).map_err(|error| format!("{}: {error}", path.display()))
}

/// Apply non-overlapping UTF-16-converted edits to one string, highest offset first.
fn apply_text(text: &str, edits: &[ByteEdit]) -> Option<String> {
    let mut clean: Vec<&ByteEdit> =
        edits.iter().filter(|(start, end, new)| start != end || !new.is_empty()).collect();
    clean.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.cmp(&a.1)));
    let mut previous_start = usize::MAX;
    for (start, end, _) in &clean {
        if start > end
            || *end > text.len()
            || !text.is_char_boundary(*start)
            || !text.is_char_boundary(*end)
            || *end > previous_start
        {
            return None;
        }
        previous_start = *start;
    }
    let mut result = text.to_owned();
    for (start, end, new) in &clean {
        result.replace_range(*start..*end, new);
    }
    Some(result)
}

fn rollback(written: &[(PathBuf, Vec<u8>)]) -> bool {
    let mut restored = true;
    for (path, original) in written.iter().rev() {
        if crate::app::edit::atomic::write_atomically(path, original).is_err() {
            restored = false;
        }
    }
    restored
}

#[path = "rename_edit.rs"]
mod rename_edit;
pub(crate) use rename_edit::{rename_sites, rewrite_new_text};

#[cfg(test)]
#[path = "workspace_edit_tests.rs"]
mod tests;
