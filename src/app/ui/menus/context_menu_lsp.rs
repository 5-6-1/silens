//! Language-service rows for the text's right-click menu.

use super::super::icons::Glyph;
use crate::Action;

pub(crate) use crate::configure::plain::session::SemanticMenu;

pub(crate) fn semantic_state(ctx: &egui::Context) -> SemanticMenu {
    crate::configure::plain::session::with(ctx, |session| session.lsp_menu)
}

/// Publish this frame's availability before the editor is painted.
pub(crate) fn publish(ctx: &egui::Context, state: SemanticMenu) {
    crate::configure::plain::session::with(ctx, |session| session.lsp_menu = state);
}

/// Reading and navigation: where a symbol comes from and where it is used.
pub(crate) const NAVIGATION: &[(Glyph, &str, Action)] = &[
    (Glyph::Goto, "menu-lsp-definition", Action::LspDefinition),
    (Glyph::Goto, "menu-lsp-declaration", Action::LspDeclaration),
    (Glyph::Goto, "menu-lsp-type-definition", Action::LspTypeDefinition),
    (Glyph::Goto, "menu-lsp-implementation", Action::LspImplementation),
    (Glyph::Find, "menu-lsp-references", Action::LspReferences),
];

/// Changing code: the items a reader reaches for when editing a symbol.
pub(crate) const REFACTOR: &[(Glyph, &str, Action)] = &[
    (Glyph::Rename, "menu-lsp-rename", Action::LspRename),
    (Glyph::Check, "menu-lsp-code-actions", Action::LspCodeActions),
];

/// Formatting follows refactoring as its own group; its label depends on the selection.
pub(crate) const FORMAT: (Glyph, &str, Action) =
    (Glyph::Refresh, "menu-lsp-format", Action::LspFormat);

pub(crate) fn format_label(has_selection: bool) -> &'static str {
    if has_selection { "menu-lsp-format-selection" } else { "menu-lsp-format-document" }
}
