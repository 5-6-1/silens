//! Turning one painted plain-text frame into the state the next frame reads.
//!
//! The shared viewer draws and edits one document; the plain configuration owns the tab state
//! beside that document. Settling an outcome here keeps that bookkeeping in the configuration
//! and hands the shell only the choices it alone can carry out.

use std::path::Path;

use crate::TabState;

use super::viewer::ViewOutcome;

/// Choices from one frame that need the shell, once the model has been let go.
pub(crate) struct Settled {
    /// An action picked from the right-click menu; the caller applies it like a menu-bar item.
    pub(crate) menu: Option<crate::Action>,
    /// The row that stopped the wrap index; the caller turns wrap off for the tab and says so.
    pub(crate) long_row: Option<usize>,
    /// Bottom edge of the caret cell on screen for language popups.
    pub(crate) caret_anchor: Option<egui::Pos2>,
    /// The word character under a resting pointer for language hovers.
    pub(crate) pointer_hover: Option<crate::lsp::hover::PointerHover>,
}

/// Take one frame's outcome into the tab.
///
/// The snapshot, the document node, wrap progress, fold clicks, edit bookkeeping and the saved
/// offsets belong to the plain state and are written here. What is left is the handful of
/// actions only the shell can perform, returned as [`Settled`].
pub(crate) fn settle(
    ui: &egui::Ui, state: &mut TabState, path: Option<&Path>, crlf: bool, rows_before: usize,
    next_gen: &mut u64, outcome: ViewOutcome,
) -> Settled {
    let doc = state.edit.editor.as_mut().expect("the model was just built");
    state.view.report.record(outcome.snapshot);
    super::document_node::show(ui, doc, path);
    state.view.wrap_phase = outcome.wrap;
    let menu = outcome.menu;
    if let Some(row) = outcome.fold_toggle {
        state.view.folds.toggle(doc, row);
        ui.ctx().request_repaint();
    }
    if outcome.changed || doc.take_changed() {
        super::model::note_edit(state, crlf, rows_before, next_gen);
    }
    if std::env::var_os("SILENS_TIMING").is_some() {
        eprintln!("[viewer] offset={:.1}", outcome.offset);
    }
    state.view.edit_offset = outcome.offset;
    state.view.x_offset = outcome.x_offset;
    // An index that stopped at a row it cannot cover leaves the rest of that row undrawn:
    // drop it, so turning wrap back on measures afresh instead of reusing a truncated map.
    let long_row = outcome.long_row;
    if long_row.is_some() {
        state.view.wrap_cache = None;
    }
    Settled {
        menu,
        long_row,
        caret_anchor: outcome.caret_anchor,
        pointer_hover: outcome.pointer_hover,
    }
}

#[cfg(test)]
#[path = "frame_tests.rs"]
mod tests;
