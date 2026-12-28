//! Whole-workspace undo and redo, including the still-open tab changed by a live rename.

use super::{AppliedEdit, Change, EditPlan, HistoryResult, friendly_canonical, rollback};
use crate::App;
use std::path::{Path, PathBuf};

impl EditPlan {
    /// Apply the other files and join them to a live rename already committed in an open tab.
    pub(crate) fn apply_with_open(
        self, app: &mut App, index: usize, path: &Path, before: String, after: String,
    ) -> Result<bool, String> {
        let (mut changed, mut record) = self.apply_recording(app)?;
        if after != before {
            let open = Change::Open {
                index,
                path: friendly_canonical(path),
                edits: Vec::new(),
                before,
                after,
            };
            match record.as_mut() {
                Some(record) => record.changes.insert(0, open),
                None => record = Some(AppliedEdit { changes: vec![open] }),
            }
            changed = true;
        }
        if let Some(record) = record {
            app.lsp.workspace_undo.push(record);
            app.lsp.workspace_redo.clear();
        }
        Ok(changed)
    }
}

impl AppliedEdit {
    /// Whether the top of the history belongs to the document the reader is looking at.
    /// Other tabs keep their ordinary undo history even while a workspace batch is remembered.
    fn owns_active(&self, app: &App, undo: bool) -> bool {
        let Some(active) = app.file_path_of(app.active).map(|path| friendly_canonical(&path))
        else {
            return false;
        };
        self.changes.iter().any(|change| {
            let Change::Open { path, before, after, .. } = change else { return false };
            if *path != active {
                return false;
            }
            let expected = if undo { after } else { before };
            app.state[app.active]
                .edit
                .editor
                .as_ref()
                .is_some_and(|doc| doc.text().as_ref() == expected)
        })
    }

    /// Move every open tab and every file written by this batch in one direction.
    ///
    /// Nothing is changed until every target still holds the text this batch left there. If a
    /// later step fails, the tabs and files already moved are put back before returning.
    fn rewind(&self, app: &mut App, undo: bool) -> Result<(), String> {
        enum Step<'a> {
            Open { index: usize, target: &'a str },
            Disk { path: &'a Path, inverse: &'a [u8], target: &'a [u8] },
        }
        let mut steps = Vec::new();
        for change in &self.changes {
            match change {
                Change::Open { path, before, after, .. } => {
                    let open = (0..app.tabs.len())
                        .find(|&i| {
                            app.file_path_of(i).is_some_and(|p| friendly_canonical(&p) == *path)
                        })
                        .ok_or_else(|| {
                            format!("cannot undo: {} is no longer open", path.display())
                        })?;
                    let doc = app
                        .state
                        .get(open)
                        .and_then(|state| state.edit.editor.as_ref())
                        .ok_or_else(|| {
                            format!("cannot undo: {} has no editable text", path.display())
                        })?;
                    let (expected, target) = if undo {
                        (after.as_str(), before.as_str())
                    } else {
                        (before.as_str(), after.as_str())
                    };
                    if doc.text().as_ref() != expected {
                        return Err(format!(
                            "cannot undo: {} changed after the workspace edit",
                            path.display()
                        ));
                    }
                    steps.push(Step::Open { index: open, target });
                }
                Change::Disk { path, original, new } => {
                    if app.tabs.iter().enumerate().any(|(i, _)| {
                        app.file_path_of(i).is_some_and(|p| friendly_canonical(&p) == *path)
                    }) {
                        return Err(format!(
                            "cannot undo: {} is now open; close it and try again",
                            path.display()
                        ));
                    }
                    let current = std::fs::read(path).map_err(|error| {
                        format!("cannot undo: cannot read {}: {error}", path.display())
                    })?;
                    let (expected, inverse, target) = if undo {
                        (new.as_slice(), new.as_slice(), original.as_slice())
                    } else {
                        (original.as_slice(), original.as_slice(), new.as_slice())
                    };
                    if current != expected {
                        return Err(format!(
                            "cannot undo: {} changed after the workspace edit",
                            path.display()
                        ));
                    }
                    steps.push(Step::Disk { path, inverse, target });
                }
            }
        }

        let mut moved: Vec<usize> = Vec::new();
        let mut problem = None;
        for step in &steps {
            let Step::Open { index, target } = step else { continue };
            let Some(doc) = app.state.get_mut(*index).and_then(|state| state.edit.editor.as_mut())
            else {
                problem = Some("a document became read-only".to_owned());
                break;
            };
            let changed = if undo { doc.undo() } else { doc.redo() };
            if changed {
                moved.push(*index);
            }
            if !changed || doc.text().as_ref() != *target {
                problem = Some("its undo history has moved on".to_owned());
                break;
            }
        }
        if let Some(problem) = problem {
            restore_opens(app, &moved, !undo);
            return Err(format!("cannot undo the workspace edit: {problem}"));
        }

        let mut written: Vec<(PathBuf, Vec<u8>)> = Vec::new();
        for step in &steps {
            let Step::Disk { path, inverse, target } = step else { continue };
            if let Err(error) = crate::app::edit::atomic::write_atomically(path, target) {
                let restored_files = rollback(&written);
                restore_opens(app, &moved, !undo);
                let tail = if restored_files {
                    "earlier files were restored"
                } else {
                    "not every earlier file could be restored"
                };
                return Err(format!("cannot write {}: {error}; {tail}", path.display()));
            }
            written.push(((*path).to_path_buf(), (*inverse).to_vec()));
        }
        for index in moved {
            app.note_edit_changed(index);
        }
        Ok(())
    }
}

fn restore_opens(app: &mut App, indices: &[usize], undo: bool) {
    for &index in indices.iter().rev() {
        if let Some(doc) = app.state.get_mut(index).and_then(|state| state.edit.editor.as_mut()) {
            let _ = if undo { doc.undo() } else { doc.redo() };
        }
    }
}

/// Undo or redo one confirmed workspace batch as a unit.
///
/// A history entry is only spent when the active tab is one of its open documents and still
/// holds the side this step would leave behind. Otherwise the active tab keeps its local undo.
pub(crate) fn step_history(app: &mut App, undo: bool) -> HistoryResult {
    let entry = if undo { app.lsp.workspace_undo.pop() } else { app.lsp.workspace_redo.pop() };
    let Some(entry) = entry else { return HistoryResult::NotApplicable };
    if !entry.owns_active(app, undo) {
        if undo {
            app.lsp.workspace_undo.push(entry);
        } else {
            app.lsp.workspace_redo.push(entry);
        }
        return HistoryResult::NotApplicable;
    }
    app.lsp.history_replaying = true;
    let result = entry.rewind(app, undo);
    app.lsp.history_replaying = false;
    match result {
        Ok(()) => {
            if undo {
                app.lsp.workspace_redo.push(entry);
            } else {
                app.lsp.workspace_undo.push(entry);
            }
            HistoryResult::Applied
        }
        Err(message) => {
            if undo {
                app.lsp.workspace_undo.push(entry);
            } else {
                app.lsp.workspace_redo.push(entry);
            }
            HistoryResult::Blocked(message)
        }
    }
}

/// Whether the next Ctrl+Z/Ctrl+Y belongs to a whole workspace batch rather than one tab.
pub(crate) fn claims_history(app: &App, undo: bool) -> bool {
    let stack = if undo { &app.lsp.workspace_undo } else { &app.lsp.workspace_redo };
    stack.last().is_some_and(|edit| edit.owns_active(app, undo))
}

fn undo_claim() -> egui::Id {
    egui::Id::unique("silens/workspace-undo-claimed")
}

fn redo_claim() -> egui::Id {
    egui::Id::unique("silens/workspace-redo-claimed")
}

fn history_request() -> egui::Id {
    egui::Id::unique("silens/workspace-history-request")
}

/// Publish which whole-workspace undo steps the active tab currently owns.
///
/// The plain document translates Helix `u`/`U` without access to the other tabs. These frame
/// hints let that translator hand only the claimed key back to the App, where the batch lives.
pub(crate) fn publish_history_claims(app: &App, ctx: &egui::Context) {
    let undo = claims_history(app, true);
    let redo = claims_history(app, false);
    ctx.data_mut(|data| {
        data.insert_temp(undo_claim(), undo);
        data.insert_temp(redo_claim(), redo);
    });
}

pub(crate) fn modal_key_is_claimed(ctx: &egui::Context, undo: bool) -> bool {
    let id = if undo { undo_claim() } else { redo_claim() };
    ctx.data(|data| data.get_temp::<bool>(id).unwrap_or(false))
}

/// Let a focused Helix editor defer a claimed `u`/`U` key instead of undoing one tab locally.
pub(crate) fn modal_history(ctx: &egui::Context, eligible: bool, chars: &[char]) -> bool {
    if !eligible {
        return false;
    }
    let undo = match chars {
        ['u'] => true,
        ['U'] => false,
        _ => return false,
    };
    if modal_key_is_claimed(ctx, undo) {
        request_modal_history(ctx, undo);
        true
    } else {
        false
    }
}

pub(crate) fn request_modal_history(ctx: &egui::Context, undo: bool) {
    ctx.data_mut(|data| data.insert_temp(history_request(), undo));
}

pub(crate) fn take_modal_history(ctx: &egui::Context) -> Option<bool> {
    ctx.data_mut(|data| data.remove_temp::<bool>(history_request()))
}

pub(super) fn plural(count: usize) -> &'static str {
    if count == 1 { "" } else { "s" }
}

pub(super) fn short(text: &str) -> String {
    let mut out = String::new();
    for (at, line) in text.lines().enumerate() {
        if at >= 3 || out.len() > 160 {
            out.push_str(" …");
            break;
        }
        if at > 0 {
            out.push_str(" ⏎ ");
        }
        out.extend(line.chars().take(80));
    }
    out
}
