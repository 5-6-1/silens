//! Validated workspace-edit preview.

use super::keys::swallow_keys;
use crate::App;
use crate::i18n::t;

fn apply_pending(app: &mut App) {
    let Some(plan) = app.lsp.pending_edit.take() else { return };
    app.lsp.pending_title.clear();
    match plan.apply(app) {
        Ok(changed) => app
            .lsp
            .say(t(if changed { "lsp-notice-applied" } else { "lsp-notice-no-changes" }), false),
        Err(error) => app.lsp.say(error, true),
    }
}

fn cancel_pending(app: &mut App) {
    app.lsp.pending_edit = None;
    app.lsp.pending_title.clear();
}

/// A preview is modal: its confirmation keys belong to it, never to the editor underneath.
///
/// The card is painted after the document, so leaving Enter in the frame let the document split
/// the identifier under the caret before the queued edits were applied. Every key is consumed
/// while the card is open; only the pointer reaches the buttons drawn at the end of the frame.
pub(super) fn pending_keys(app: &mut App, ctx: &egui::Context) -> bool {
    if app.lsp.pending_edit.is_none() {
        return false;
    }
    let apply =
        ctx.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.ctrl && !i.modifiers.alt);
    let cancel = ctx.input(|i| i.key_pressed(egui::Key::Escape));
    swallow_keys(ctx);
    if cancel {
        cancel_pending(app);
    } else if apply {
        apply_pending(app);
    }
    true
}

/// A validated workspace edit is shown here before anything touches a document or a file.
pub(super) fn draw_preview(app: &mut App, ctx: &egui::Context) {
    let Some(plan) = app.lsp.pending_edit.as_ref() else { return };
    let title = app.lsp.pending_title.clone();
    let summary = plan.summary();
    let mut apply = false;
    let mut cancel = false;
    egui::Window::new(title)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_TOP, [0.0, 120.0])
        .show(ctx, |ui| {
            ui.set_max_width(620.0);
            ui.label(t("lsp-preview-hint"));
            ui.separator();
            egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                for line in &summary {
                    ui.label(egui::RichText::new(line).monospace().size(12.0));
                }
            });
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button(t("lsp-preview-apply")).clicked() {
                    apply = true;
                }
                if ui.button(t("lsp-common-cancel")).clicked() {
                    cancel = true;
                }
            });
        });
    if cancel {
        cancel_pending(app);
    } else if apply {
        apply_pending(app);
    }
}
