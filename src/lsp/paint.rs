//! The language tool's read-only contributions to whatever the shell is drawing.
//!
//! A body asks the shell for these values through `App` instead of reaching into the language
//! service's fields, so the configuration layer never names an LSP type.

use super::{Diagnostic, LspInlayHint, SemanticOverlay, workspace_edit};
use crate::App;
use std::path::Path;

impl App {
    /// The marks the language tool has ready for the file about to be drawn, copied before the
    /// body borrows its tab: diagnostics, inlay hints and the semantic overlay.
    pub(crate) fn lsp_paint_marks(
        &self, path: Option<&Path>,
    ) -> (Vec<Diagnostic>, Vec<LspInlayHint>, Option<SemanticOverlay>) {
        let diagnostics =
            path.and_then(|path| self.lsp.diagnostics.get(path)).cloned().unwrap_or_default();
        let inlays = path.and_then(|path| self.lsp.inlay.get(path)).cloned().unwrap_or_default();
        (diagnostics, inlays, self.lsp.semantic_for(path))
    }

    /// Whether the next undo or redo belongs to a whole workspace edit rather than one tab.
    pub(crate) fn lsp_claims_history(&self, undo: bool) -> bool {
        workspace_edit::claims_history(self, undo)
    }

    /// Draw the language tool's own chip in the status strip.
    pub(crate) fn lsp_status_chip(&mut self, ui: &mut egui::Ui) {
        crate::app::ui::lsp::status_chip(self, ui);
    }
}
