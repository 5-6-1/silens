//! Keys, status entry point, panels and popups for language services.

use super::{PopupKind, StatusTone, edit, status_view, workspace_edit};
use crate::App;
use crate::i18n::t;
use serde_json::{Map, Value};
mod completion;
mod completion_columns;
mod keys;
mod panel;
mod signature;
mod windows;
pub(crate) use keys::shortcuts_allowed;
pub(super) use keys::{PopupOutcome, popup_action};
use signature::signature_window;
pub(crate) use windows::PopupFootprint;
use windows::{PopupDraw, popup_window};

/// Publish right-click availability and follow the Ctrl-click the shell took from last frame.
pub(crate) fn poll_pointer(app: &mut App, ctx: &egui::Context, click: Option<usize>) {
    if let Some(index) = click
        && app.lsp.rename.is_none()
    {
        // With no available language server, Ctrl-click is simply an ordinary click.
        let _ = edit::request_at_byte(app, "textDocument/definition", Map::new(), Some(index));
    }
    let has_selection = app
        .state
        .get(app.active)
        .and_then(|state| state.edit.editor.as_ref())
        .and_then(|doc| doc.selection())
        .is_some_and(|(from, to)| from != to);
    let ready = edit::context(app).is_some() && app.lsp.rename.is_none();
    crate::app::ui::context_menu::publish(
        ctx,
        crate::app::ui::context_menu::SemanticMenu { ready, has_selection },
    );
}

/// Run a language feature picked from the editor's right-click menu.
pub(crate) fn invoke_context(app: &mut App, action: crate::Action) {
    match action {
        crate::Action::LspDefinition => ask(app, "textDocument/definition", Map::new()),
        crate::Action::LspDeclaration => ask(app, "textDocument/declaration", Map::new()),
        crate::Action::LspTypeDefinition => ask(app, "textDocument/typeDefinition", Map::new()),
        crate::Action::LspImplementation => ask(app, "textDocument/implementation", Map::new()),
        crate::Action::LspReferences => ask(app, "textDocument/references", Map::new()),
        crate::Action::LspRename => super::rename::start(app),
        crate::Action::LspCodeActions => request_code_actions(app),
        crate::Action::LspFormat => request_format(app),
        _ => {}
    }
}

pub(crate) fn handle_keys(app: &mut App, ctx: &egui::Context) {
    super::rename::ensure_live(app, ctx);
    if super::rename::handle_keys(app, ctx) {
        return;
    }
    if super::snippet_keys::handle_keys(app, ctx) {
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
    let owns_completion = app.lsp.owns_completion(app.active_path().as_deref());
    // Helix insert completion (Ctrl-x) arrives as a cut; it belongs to the server when owned.
    if owns_completion && keys::helix_insert_completion_chord(ctx) {
        ctx.input_mut(|input| input.events.retain(|event| !matches!(event, egui::Event::Cut)));
        ask(app, "textDocument/completion", Map::new());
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
    } else if owns_completion && command && pressed(egui::Key::Space) {
        ask(app, "textDocument/completion", Map::new());
        consume(egui::Key::Space);
    } else if command && shift && pressed(egui::Key::I) {
        request_format(app);
        consume(egui::Key::I);
    } else if command && pressed(egui::Key::Period) {
        request_code_actions(app);
        consume(egui::Key::Period);
    } else if pressed(egui::Key::F2) {
        consume(egui::Key::F2);
        super::rename::start(app);
    }
}

fn request_format(app: &mut App) {
    let selected = app
        .state
        .get(app.active)
        .and_then(|s| s.edit.editor.as_ref())
        .and_then(|d| d.selection())
        .is_some_and(|(from, to)| from != to);
    let method = if selected { "textDocument/rangeFormatting" } else { "textDocument/formatting" };
    ask(app, method, Map::new());
}

fn request_code_actions(app: &mut App) {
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
    super::snippet::finish(app);
    let Some(popup) = app.lsp.popup.take() else { return };
    app.lsp.completion_request = None;
    app.lsp.completion_typing = None;
    let Some(item) = popup.items.get(selected).cloned() else { return };
    match popup.kind {
        PopupKind::Completion => completion::accept(app, &item, popup.origin.as_deref()),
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
                    Ok(plan) => match plan.apply(app) {
                        Ok(true) => app.lsp.say(t("lsp-notice-applied"), false),
                        Ok(false) => app.lsp.say(t("lsp-notice-no-changes"), false),
                        Err(error) => app.lsp.say(error, true),
                    },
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
                completion::send_command(app, &path, &command);
            }
        }
        PopupKind::Hover => {}
    }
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
    // Resolve the first screenful alongside the highlighted row so the common choices show
    // their signature and return type without requiring the reader to visit each one first.
    const EAGER: usize = 12;
    let Some(popup) = app.lsp.popup.as_mut().filter(|p| matches!(p.kind, PopupKind::Completion))
    else {
        return;
    };
    let Some(origin) = popup.origin.clone() else { return };
    let root = super::config::project_root(&origin);
    let Some(language) = super::config::language_of(&origin) else { return };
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
    for raw in outgoing {
        app.lsp.clients[index].request("completionItem/resolve", raw, &origin);
    }
}

pub(crate) fn draw(app: &mut App, ctx: &egui::Context) {
    panel::draw_panel(app, ctx);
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
        Some(popup) => popup_window(
            popup,
            ctx,
            anchor,
            fresh,
            &mut app.lsp.popup_footprint,
            &mut app.lsp.popup_list,
        ),
        None => {
            windows::forget_list_view(&mut app.lsp.popup_list);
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
