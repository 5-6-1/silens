//! Turning one painted plain-text frame into the state the next frame reads.
//!
//! The shared viewer draws and edits one document; the plain configuration owns the tab state
//! beside that document. Settling an outcome here keeps that bookkeeping in the configuration
//! and hands the shell only the choices it alone can carry out.

use std::path::Path;

use crate::TabState;
use silens::types::document::TextData;

use super::viewer::{ViewInputs, ViewOutcome, ViewSettings, view};
use crate::lsp::hover::PointerHover;

/// Choices from one frame that need the shell, once the model has been let go.
pub(crate) struct Settled {
    /// An action picked from the right-click menu; the caller applies it like a menu-bar item.
    pub(crate) menu: Option<crate::Action>,
    /// The row that stopped the wrap index; the caller turns wrap off for the tab and says so.
    pub(crate) long_row: Option<usize>,
    /// Bottom edge of the caret cell on screen for language popups.
    pub(crate) caret_anchor: Option<egui::Pos2>,
    /// The word character under a resting pointer for language hovers.
    pub(crate) pointer_hover: Option<PointerHover>,
}

/// What the shell hands the plain configuration before a frame starts.
pub(crate) struct FrameStart<'a> {
    pub(crate) text: &'a TextData,
    pub(crate) path: Option<&'a Path>,
    pub(crate) read_only: bool,
    pub(crate) wrap_on: bool,
    pub(crate) key_mode: crate::settings::KeyMode,
    pub(crate) editable: bool,
    pub(crate) overlay: Option<&'static crate::highlight_overlay::Overlay>,
    /// Whether a configured language service owns completion for this document.
    pub(crate) lsp_completion: bool,
}

/// Make the plain message ready before the viewer paints it.
///
/// Builds or reuses the model, starts the wrap worker for a mapping, invalidates the shaped rows
/// when the theme changed, publishes the key table, places a requested byte and hands the extra
/// cursors and completion list their turn. Returns the row count before this frame edits.
pub(crate) fn begin(_ui: &egui::Ui, state: &mut TabState, start: FrameStart<'_>) -> usize {
    state.view.syntax.set_overlay(start.overlay);
    super::model::prepare_model(state, start.text, start.path, start.read_only);
    // The wrap index of a mapping is measured on its own thread, never on the frame.
    super::wrap_tail::advance(state, start.wrap_on);
    // A different appearance means different colours baked into every galley.
    let dark = crate::theme::snapshot_is_dark();
    if state.view.cached_dark != dark {
        state.view.cached_dark = dark;
        state.view.rows.clear();
    }
    let TabState { edit, view: view_state, instance, .. } = state;
    let doc = edit.editor.as_mut().expect("the model was just built");
    let rows_before = doc.line_count();
    view_state.edit_pending = false;
    if let Some(session) = instance.as_mut().map(|instance| &mut instance.session) {
        super::keys::helix_run::publish(session, start.key_mode == crate::settings::KeyMode::Helix);
    }
    // A byte asked to be shown — a jump, a search hit, the place a switch is about to land on.
    // This runs after the publication above because the translator's state is written there.
    if let Some(at) = view_state.reveal.take() {
        let at = at.min(doc.len());
        let placed = if let Some(session) = instance.as_mut().map(|instance| &mut instance.session)
        {
            super::keys::helix_state::place_pointer(session, doc, at, false)
        } else {
            false
        };
        if !placed {
            // No translator: the buffer is the only truth, so move it and let the follow
            // notice by clearing the row it last showed.
            doc.move_caret(at, false);
            view_state.followed_caret = usize::MAX;
        }
    }
    // Extra cursors belong to the ordinary key table; hx keeps its own, so a tab that types
    // with hx (or is read-only, or is not text at all) must not keep stale ones.
    super::doc::multi::publish(
        doc,
        start.editable && !start.read_only && start.key_mode != crate::settings::KeyMode::Helix,
    );
    view_state.complete.yield_to_server(start.lsp_completion);
    rows_before
}

/// Run one whole text frame: prepare, paint and settle in the order the plain state expects.
///
/// The viewer tool paints the document; the plain state around it is prepared and settled here,
/// so the shell only gathers the copied inputs and carries out the returned [`Settled`] choices.
#[allow(clippy::too_many_arguments)]
pub(crate) fn show(
    ui: &mut egui::Ui, state: &mut TabState, index: usize, start: FrameStart<'_>,
    paint: ViewInputs<'_>, next_gen: &mut u64,
) -> Settled {
    let crlf = start.text.crlf;
    let path = start.path;
    let rows_before = begin(ui, state, start);
    let TabState { edit, view: view_state, instance, .. } = state;
    let doc = edit.editor.as_mut().expect("the model was just built");
    let session = instance.as_mut().map(|instance| &mut instance.session);
    let settings = &mut ViewSettings::assemble(view_state, session, paint);
    let outcome = view(ui, doc, index, settings);
    settle(ui, state, path, crlf, rows_before, next_gen, outcome)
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
