//! Asking the server to fill in completion details for the highlighted row.

use super::super::{LspSession, PopupKind};
use crate::App;

/// Ask once for the documentation and extra edits of the highlighted completion.
pub(super) fn resolve_selected(app: &mut App, lsp: &mut LspSession) {
    // Resolve the first screenful alongside the highlighted row so the common choices show
    // their signature and return type without requiring the reader to visit each one first.
    const EAGER: usize = 12;
    let Some(popup) = lsp.popup.as_mut().filter(|p| matches!(p.kind, PopupKind::Completion)) else {
        return;
    };
    let Some(origin) = popup.origin.clone() else { return };
    let root = super::super::config::project_root(&origin);
    let Some(language) = super::super::config::language_of(&origin) else { return };
    let Some(index) = app
        .lsp
        .clients
        .iter()
        .position(|c| c.root == root && c.language == language && c.initialized)
    else {
        return;
    };
    let mut outgoing = Vec::new();
    for (position, item) in popup.items.iter_mut().enumerate() {
        if position >= EAGER && position != popup.selected {
            continue;
        }
        if item.resolved {
            continue;
        }
        let Some(raw) = item.resolve.clone() else { continue };
        item.resolved = true;
        outgoing.push(raw);
    }
    let owner = lsp.id;
    for raw in outgoing {
        app.lsp.clients[index].request_for("completionItem/resolve", raw, &origin, owner);
    }
}
