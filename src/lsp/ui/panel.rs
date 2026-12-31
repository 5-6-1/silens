//! Adapts the language-services panel to the shell: gathers the facts the neutral view draws
//! from and applies the actions the reader chose.

use super::super::{LspSession, Status, active_snapshot};
use crate::App;
use crate::view::lsp_panel::{self, PanelAction, PanelModel, PanelStatusLine, PanelTarget};

pub(super) fn draw_panel(app: &mut App, lsp: &mut LspSession, ctx: &egui::Context) {
    let path = app.file_path_of(app.active);
    let snapshot = active_snapshot(app);
    let outcome = {
        let diagnostics = path
            .as_ref()
            .and_then(|path| app.lsp.diagnostics.get(path))
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let target = snapshot.as_ref().map(|snapshot| {
            let client = app
                .lsp
                .clients
                .iter()
                .find(|c| c.root == snapshot.root && c.language == snapshot.language);
            let failed_start = app
                .lsp
                .failed_starts
                .iter()
                .find(|f| f.root == snapshot.root && f.language == snapshot.language);
            PanelTarget {
                language: &snapshot.language,
                root: &snapshot.root,
                command: &snapshot.command,
                approved: app.lsp.config.is_approved(
                    &snapshot.root,
                    &snapshot.language,
                    &snapshot.command,
                ),
                running: client.is_some(),
                down: client.is_some_and(|c| c.status == Status::Failed),
                failed_start: failed_start.map(|f| f.message.as_str()),
                status: client.map(|client| PanelStatusLine {
                    status: client.status,
                    message: &client.message,
                    log_line: lsp_panel::failure_log(client.status, &client.log),
                }),
            }
        });
        let model = PanelModel {
            open: app.lsp.panel_open,
            enabled: app.lsp.config.enabled,
            inlay_hints: app.lsp.config.inlay_hints,
            semantic_colors: app.lsp.config.semantic_colors,
            on_type_formatting: app.lsp.config.on_type_formatting,
            target,
            has_path: path.is_some(),
            diagnostics,
        };
        lsp_panel::draw(ctx, &model)
    };
    app.lsp.panel_open = outcome.open;
    for action in outcome.actions {
        apply(app, lsp, action);
    }
}

fn apply(app: &mut App, lsp: &mut LspSession, action: PanelAction) {
    match action {
        PanelAction::SetEnabled(enabled) => {
            app.lsp.config.enabled = enabled;
            app.lsp.config.save();
            if !enabled {
                app.lsp.disable();
            }
        }
        PanelAction::SetInlayHints(inlay) => {
            app.lsp.config.inlay_hints = inlay;
            app.lsp.config.save();
            app.lsp.inlay.clear();
            app.lsp.inlay_at.clear();
            for client in &mut app.lsp.clients {
                client.forget_inlay_hints();
            }
        }
        PanelAction::SetSemanticColors(semantic) => {
            app.lsp.config.semantic_colors = semantic;
            app.lsp.config.save();
            if semantic {
                app.lsp.refresh_semantic();
            } else {
                app.lsp.semantic.clear();
            }
        }
        PanelAction::SetOnTypeFormatting(on_type) => {
            app.lsp.config.on_type_formatting = on_type;
            app.lsp.config.save();
        }
        PanelAction::Approve => {
            if let Some(snapshot) = active_snapshot(app) {
                app.lsp.config.approve(&snapshot.root, &snapshot.language, &snapshot.command);
                app.lsp.config.save();
            }
        }
        PanelAction::Start => {
            if let Some(snapshot) = active_snapshot(app) {
                app.lsp.start(&snapshot.root, &snapshot.language, &snapshot.command);
            }
        }
        PanelAction::Stop => {
            if let Some(snapshot) = active_snapshot(app) {
                app.lsp.stop(&snapshot.root, &snapshot.language);
            }
        }
        PanelAction::Retry => {
            if let Some(snapshot) = active_snapshot(app) {
                app.lsp.stop(&snapshot.root, &snapshot.language);
                app.lsp.start(&snapshot.root, &snapshot.language, &snapshot.command);
            }
        }
        PanelAction::QuickFix(diagnostic) => {
            let mut extra = serde_json::Map::new();
            extra.insert(
                "context".to_owned(),
                serde_json::json!({"diagnostics": [diagnostic], "only": ["quickfix"]}),
            );
            super::ask(app, lsp, "textDocument/codeAction", extra);
        }
        PanelAction::GoToCurrent { from, to } => {
            if let Some(active) = app.state.get_mut(app.active).and_then(|s| s.edit.editor.as_mut())
            {
                let from = from.min(active.len());
                let to = to.min(active.len()).max(from);
                active.move_caret(from, false);
                if to > from {
                    active.move_caret(to, true);
                }
            }
        }
        PanelAction::GoToRelated { path: target, line, column } => {
            let current = app.file_path_of(app.active);
            let source = target.clone().unwrap_or_else(|| current.clone().unwrap_or_default());
            let text = if target.as_deref() == current.as_deref() {
                app.state
                    .get(app.active)
                    .and_then(|s| s.edit.editor.as_ref())
                    .map(|d| d.text().into_owned())
            } else {
                std::fs::read_to_string(&source).ok()
            };
            if let Some(text) = text {
                let byte = super::super::documents::offset_at(&text, line, column);
                super::super::edit::jump(app, &source, byte);
            }
        }
    }
}
