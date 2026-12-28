//! Language-service rows for the text's right-click menu.

use super::super::icons::Glyph;
use crate::Action;

/// Language features the active editor can offer in the right-click menu.
#[derive(Clone, Copy, Default)]
pub(crate) struct SemanticMenu {
    pub(crate) ready: bool,
    pub(crate) has_selection: bool,
}

pub(crate) fn semantic_state(ctx: &egui::Context) -> SemanticMenu {
    ctx.data(|data| {
        data.get_temp::<SemanticMenu>(egui::Id::unique("silens/lsp-menu")).unwrap_or_default()
    })
}

/// Publish this frame's availability before the editor is painted.
pub(crate) fn publish(ctx: &egui::Context, state: SemanticMenu) {
    ctx.data_mut(|data| data.insert_temp(egui::Id::unique("silens/lsp-menu"), state));
}

pub(crate) const SEMANTIC: &[(Glyph, &str, &str, Action)] = &[
    (Glyph::Goto, "menu-lsp-definition", "F12", Action::LspDefinition),
    (Glyph::Goto, "menu-lsp-declaration", "", Action::LspDeclaration),
    (Glyph::Goto, "menu-lsp-type-definition", "", Action::LspTypeDefinition),
    (Glyph::Goto, "menu-lsp-implementation", "", Action::LspImplementation),
    (Glyph::Find, "menu-lsp-references", "Shift+F12", Action::LspReferences),
    (Glyph::Rename, "menu-lsp-rename", "F2", Action::LspRename),
    (Glyph::Check, "menu-lsp-code-actions", "Ctrl+.", Action::LspCodeActions),
    (Glyph::Refresh, "menu-lsp-format", "", Action::LspFormat),
];
