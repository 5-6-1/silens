//! Keys, status entry point, panels and popups for language services.

use super::{PopupItem, PopupKind, StatusTone, edit, status_view, workspace_edit};
use crate::App;
use crate::i18n::t;
use serde_json::{Map, Value};
mod keys;
mod panel;
mod prompts;
mod windows;
pub(crate) use keys::shortcuts_allowed;
pub(super) use keys::{PopupOutcome, popup_action};
use prompts::draw_preview;
use windows::{PopupDraw, popup_window, signature_window};

pub(crate) fn handle_keys(app: &mut App, ctx: &egui::Context) {
    super::rename::ensure_live(app, ctx);
    if super::rename::handle_keys(app, ctx) {
        return;
    }
    if prompts::pending_keys(app, ctx) {
        return;
    }
    if app.lsp.panel_open && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        app.lsp.panel_open = false;
        return;
    }
    if app.lsp.signature.is_some() && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        app.lsp.signature = None;
        return;
    }
    if app.lsp.popup.is_some() && popup_keys(app, ctx) {
        // A key that drove the popup — Enter accepting a location or completion, an arrow moving
        // the selection — must not fall through and edit the document underneath it. Keys that
        // dismiss a popup on purpose are left in the input so the editor handles them normally.
        return;
    }
    if !shortcuts_allowed(app, ctx) {
        return;
    }
    let (command, shift, alt) =
        ctx.input(|i| (i.modifiers.command, i.modifiers.shift, i.modifiers.alt));
    let pressed = |key| ctx.input(|i| i.key_pressed(key));
    let consume = |key| {
        ctx.input_mut(|input| {
            let modifiers = input.modifiers;
            input.consume_key(modifiers, key);
        });
    };
    if pressed(egui::Key::F12) {
        let method = if command && shift {
            "textDocument/implementation"
        } else if shift {
            "textDocument/references"
        } else if command && alt {
            "textDocument/declaration"
        } else if command {
            "textDocument/typeDefinition"
        } else {
            "textDocument/definition"
        };
        ask(app, method, Map::new());
        consume(egui::Key::F12);
    } else if command && shift && pressed(egui::Key::Space) {
        // Signature help is also requested automatically after an opening parenthesis or comma.
        ask(app, "textDocument/signatureHelp", Map::new());
        consume(egui::Key::Space);
    } else if command && pressed(egui::Key::K) {
        ask(app, "textDocument/hover", Map::new());
        consume(egui::Key::K);
    } else if command && pressed(egui::Key::Space) {
        ask(app, "textDocument/completion", Map::new());
        consume(egui::Key::Space);
    } else if command && shift && pressed(egui::Key::I) {
        let selected = app
            .state
            .get(app.active)
            .and_then(|s| s.edit.editor.as_ref())
            .and_then(|d| d.selection())
            .is_some_and(|(from, to)| from != to);
        let method =
            if selected { "textDocument/rangeFormatting" } else { "textDocument/formatting" };
        ask(app, method, Map::new());
        consume(egui::Key::I);
    } else if command && pressed(egui::Key::Period) {
        let mut extra = Map::new();
        let path = app.file_path_of(app.active).unwrap_or_default();
        let doc = app.state.get(app.active).and_then(|s| s.edit.editor.as_ref());
        let selection =
            doc.map(|d| d.selection().filter(|(a, b)| a != b).unwrap_or((d.caret(), d.caret())));
        let diagnostics: Vec<Value> = app
            .lsp
            .diagnostics
            .get(&path)
            .map(|list| {
                list.iter()
                    .filter(|d| {
                        d.raw.is_some()
                            && selection.is_some_and(|(from, to)| {
                                d.start_byte <= to && d.end_byte.max(d.start_byte) >= from
                            })
                    })
                    .filter_map(|d| d.raw.clone())
                    .collect()
            })
            .unwrap_or_default();
        extra.insert(
            "context".to_owned(),
            serde_json::json!({"diagnostics": diagnostics, "only": ["quickfix", "refactor", "source"]}),
        );
        ask(app, "textDocument/codeAction", extra);
        consume(egui::Key::Period);
    } else if pressed(egui::Key::F2) {
        consume(egui::Key::F2);
        super::rename::start(app);
    }
}

fn ask(app: &mut App, method: &str, extra: Map<String, Value>) {
    if edit::request_at(app, method, extra).is_none() {
        app.lsp.say(t("lsp-notice-no-server"), false);
    }
}

/// Returns true when the event belongs to the popup and must not reach the editor.
fn popup_keys(app: &mut App, ctx: &egui::Context) -> bool {
    match popup_action(&mut app.lsp.popup, ctx) {
        PopupOutcome::Swallow => true,
        PopupOutcome::PassThrough => false,
        PopupOutcome::Activate(selected) => {
            activate(app, selected);
            true
        }
    }
}

/// Apply the selected popup row. Shared by keyboard activation and mouse clicks.
pub(crate) fn activate(app: &mut App, selected: usize) {
    let Some(popup) = app.lsp.popup.take() else { return };
    app.lsp.completion_request = None;
    app.lsp.completion_typing = None;
    let Some(item) = popup.items.get(selected).cloned() else { return };
    match popup.kind {
        PopupKind::Completion => accept_completion(app, &item, popup.origin.as_deref()),
        PopupKind::Locations => {
            if let Some((path, from, to)) = item.target {
                edit::jump(app, &path, from);
                if let Some(doc) =
                    app.state.get_mut(app.active).and_then(|s| s.edit.editor.as_mut())
                {
                    doc.move_caret(from, false);
                    if to > from {
                        doc.move_caret(to, true);
                    }
                }
            }
        }
        PopupKind::Actions => {
            if let Some(edit_value) = item.edit {
                let plan = workspace_edit::plan_with_clients(app, &edit_value, &app.lsp.clients);
                match plan {
                    Ok(plan) if plan.is_empty() => app.lsp.say(t("lsp-notice-no-changes"), false),
                    Ok(plan) => {
                        app.lsp.pending_edit = Some(plan);
                        app.lsp.pending_title = t("lsp-codeaction-preview-title");
                    }
                    Err(error) => app.lsp.say(error, true),
                }
            } else if let Some(action) = item.resolve {
                if let Some(ctx) = edit::context(app) {
                    app.lsp.clients[ctx.client].request("codeAction/resolve", action, &ctx.path);
                } else {
                    app.lsp.say(t("lsp-notice-no-server"), false);
                }
            } else if let Some(command) = item.command {
                let path = popup
                    .origin
                    .unwrap_or_else(|| app.file_path_of(app.active).unwrap_or_default());
                send_command(app, &path, &command);
            }
        }
        PopupKind::Hover => {}
    }
}

/// Insert a completion with its optional import edits as one undo step, then place the caret.
fn accept_completion(app: &mut App, item: &PopupItem, origin: Option<&std::path::Path>) {
    let Some((start, end)) = item.range else { return };
    let Some(ctx) = edit::context(app) else {
        app.lsp.say(t("lsp-notice-no-server"), false);
        return;
    };
    if origin.is_some_and(|origin| origin != ctx.path) {
        return;
    }
    let text = ctx.text;
    let start = start.min(text.len());
    let end = end.min(text.len()).max(start);
    let mut extras = match edit::byte_edits(&text, &item.additional_edits) {
        Ok(edits) => edits,
        Err(error) => {
            app.lsp.say(error, true);
            return;
        }
    };
    // Additional edits before the completion move its insertion point.
    let shift: isize = extras
        .iter()
        .filter(|(_, to, _)| *to <= start)
        .map(|(from, to, new_text)| new_text.len() as isize - (*to - *from) as isize)
        .sum();
    let base = (start as isize + shift).max(0) as usize;
    let inserted = item.insert.len();
    let selection = item.selection.unwrap_or((inserted, inserted));
    let sel_start = base + selection.0.min(inserted);
    let sel_end = base + selection.1.min(inserted).max(selection.0.min(inserted));
    extras.push((start, end, item.insert.clone()));
    let index = app.active;
    let changed = app
        .state
        .get_mut(index)
        .and_then(|s| s.edit.editor.as_mut())
        .is_some_and(|doc| doc.apply_lsp_edits(&extras));
    if !changed {
        return;
    }
    if let Some(doc) = app.state.get_mut(index).and_then(|s| s.edit.editor.as_mut()) {
        doc.move_caret(sel_start, false);
        if sel_end > sel_start {
            doc.move_caret(sel_end, true);
        }
    }
    app.note_edit_changed(index);
    if let Some(command) = &item.command {
        send_command(app, &ctx.path, command);
    }
}

fn send_command(app: &mut App, path: &std::path::Path, command: &Value) {
    let Some(name) = command.get("command").and_then(Value::as_str) else { return };
    let root = super::config::project_root(path);
    let Some(language) = super::config::language_of(path) else { return };
    let Some(index) = app
        .lsp
        .clients
        .iter()
        .position(|c| c.root == root && c.language == language && c.initialized)
    else {
        app.lsp.say(t("lsp-notice-no-server"), false);
        return;
    };
    let arguments = command.get("arguments").cloned().unwrap_or_else(|| serde_json::json!([]));
    let params = serde_json::json!({"command": name, "arguments": arguments});
    app.lsp.clients[index].request("workspace/executeCommand", params, path);
}

pub(crate) fn status_chip(app: &mut App, ui: &mut egui::Ui) {
    let path = app.file_path_of(app.active);
    let Some(view) = status_view(&app.lsp, path.as_deref()) else {
        return;
    };
    let colour = match view.tone {
        StatusTone::Quiet => crate::theme::text3(),
        StatusTone::Active => crate::theme::accent(),
        StatusTone::Error => crate::theme::error(),
    };
    let shown = format!("LSP · {}", view.label);
    if ui
        .add(egui::Button::new(egui::RichText::new(shown).size(10.5).color(colour)).frame(false))
        .on_hover_text(t("view-language-services"))
        .clicked()
    {
        app.lsp.panel_open = !app.lsp.panel_open;
    }
}

/// Ask once for the documentation and extra edits of the highlighted completion.
fn resolve_selected(app: &mut App) {
    let Some(popup) = app.lsp.popup.as_mut() else { return };
    if !matches!(popup.kind, PopupKind::Completion) {
        return;
    }
    let Some(item) = popup.items.get_mut(popup.selected) else { return };
    if item.resolved {
        return;
    }
    let Some(raw) = item.resolve.clone() else { return };
    item.resolved = true;
    let Some(origin) = popup.origin.clone() else { return };
    let root = super::config::project_root(&origin);
    let Some(language) = super::config::language_of(&origin) else { return };
    if let Some(index) = app
        .lsp
        .clients
        .iter()
        .position(|c| c.root == root && c.language == language && c.initialized)
    {
        app.lsp.clients[index].request("completionItem/resolve", raw, &origin);
    }
}

pub(crate) fn draw(app: &mut App, ctx: &egui::Context) {
    panel::draw_panel(app, ctx);
    draw_preview(app, ctx);
    resolve_selected(app);
    let pointer_hover = app.lsp.hover_active.is_some()
        && matches!(app.lsp.popup.as_ref(), Some(popup) if matches!(popup.kind, PopupKind::Hover));
    let anchor = if pointer_hover {
        app.lsp.hover_anchor.map(|at| at + egui::vec2(12.0, 14.0)).or(app.lsp.anchor)
    } else {
        app.lsp.anchor
    };
    let hover_visible =
        matches!(app.lsp.popup.as_ref(), Some(popup) if matches!(popup.kind, PopupKind::Hover));
    let fresh = app.lsp.hover_scroll_fresh;
    let drawn = match &app.lsp.popup {
        Some(popup) => popup_window(popup, ctx, anchor, fresh),
        None => {
            windows::forget_list_view(ctx);
            PopupDraw { chosen: None, hover_rect: None }
        }
    };
    if hover_visible {
        app.lsp.hover_scroll_fresh = false;
    }
    app.lsp.hover_card = if pointer_hover { drawn.hover_rect } else { None };
    if let Some(index) = drawn.chosen {
        activate(app, index);
        return;
    }
    if app.lsp.popup.is_none()
        && let Some(help) = &app.lsp.signature
    {
        signature_window(help, ctx, anchor);
    }
    if let Some(notice) = &app.lsp.notice {
        let colour = if notice.error { crate::theme::error() } else { crate::theme::text2() };
        egui::Area::new(egui::Id::unique("lsp-notice"))
            .order(egui::Order::Foreground)
            .anchor(egui::Align2::RIGHT_BOTTOM, [-16.0, -44.0])
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style()).inner_margin(8.0).show(ui, |ui| {
                    ui.label(egui::RichText::new(&notice.text).color(colour).size(12.0));
                });
            });
    }
}
