//! Keys, status entry point, panels and popups for language services.
//!
//! This controller lives with the shell that owns the window; the language layer keeps only
//! the session state and the protocol, and the floating windows are drawn by `crate::view`.

use crate::App;
use crate::configure::input_facts::InputFacts;
use crate::i18n::t;
use crate::lsp::{LspSession, PopupKind, StatusTone, edit, status_view, workspace_edit};
use crate::view::lsp_signature::signature_window;
use crate::view::lsp_windows::{PopupDraw, popup_window};
use serde_json::{Map, Value};
mod completion;
mod keys;
mod panel;
mod resolve;
pub(crate) use keys::{PopupOutcome, popup_action, shortcuts_allowed};

/// Publish right-click availability and follow the Ctrl-click the shell took from last frame.
pub(crate) fn poll_pointer(app: &mut App, click: Option<usize>) {
    let _ = app.with_lsp_session(|app, lsp| poll_pointer_in(app, lsp, click));
}

fn poll_pointer_in(app: &mut App, lsp: &mut LspSession, click: Option<usize>) {
    if let Some(index) = click
        && lsp.rename.is_none()
    {
        // With no available language server, Ctrl-click is simply an ordinary click.
        let _ = edit::request_at_byte(app, lsp, "textDocument/definition", Map::new(), Some(index));
    }
    let has_selection = app
        .state
        .get(app.active)
        .and_then(|state| state.edit.editor.as_ref())
        .and_then(|doc| doc.selection())
        .is_some_and(|(from, to)| from != to);
    let ready = edit::context(app).is_some() && lsp.rename.is_none();
    if let Some(session) = app.session_mut() {
        crate::app::ui::context_menu::publish(
            session,
            crate::app::ui::context_menu::SemanticMenu { ready, has_selection },
        );
    }
}

/// Run a language feature picked from the editor's right-click menu.
pub(crate) fn invoke_context(app: &mut App, action: crate::Action) {
    let _ = app.with_lsp_session(|app, lsp| invoke_context_in(app, lsp, action));
}

fn invoke_context_in(app: &mut App, lsp: &mut LspSession, action: crate::Action) {
    match action {
        crate::Action::LspDefinition => ask(app, lsp, "textDocument/definition", Map::new()),
        crate::Action::LspDeclaration => ask(app, lsp, "textDocument/declaration", Map::new()),
        crate::Action::LspTypeDefinition => {
            ask(app, lsp, "textDocument/typeDefinition", Map::new())
        }
        crate::Action::LspImplementation => {
            ask(app, lsp, "textDocument/implementation", Map::new())
        }
        crate::Action::LspReferences => ask(app, lsp, "textDocument/references", Map::new()),
        crate::Action::LspRename => crate::lsp::rename::start(app, lsp),
        crate::Action::LspCodeActions => request_code_actions(app, lsp),
        crate::Action::LspFormat => request_format(app, lsp),
        _ => {}
    }
}

pub(crate) fn handle_keys(
    app: &mut App, shell: &dyn crate::app::shell_port::ShellPort, input: &InputFacts<'_>,
) {
    let _ = app.with_lsp_session(|app, lsp| handle_keys_in(app, lsp, shell, input));
}

fn handle_keys_in(
    app: &mut App, lsp: &mut LspSession, shell: &dyn crate::app::shell_port::ShellPort,
    input: &InputFacts<'_>,
) {
    crate::lsp::rename::ensure_live(app, lsp, shell);
    if crate::lsp::rename::handle_keys(app, lsp, shell, input) {
        return;
    }
    if crate::lsp::snippet_keys::handle_keys(app, lsp, shell, input) {
        return;
    }
    if app.lsp.panel_open && input.pressed(egui::Key::Escape) {
        app.lsp.panel_open = false;
        return;
    }
    if lsp.signature.is_some() && input.pressed(egui::Key::Escape) {
        lsp.signature = None;
        return;
    }
    if lsp.popup.is_some() && popup_keys(app, lsp, input) {
        // A key that drove the popup — Enter accepting a location or completion, an arrow moving
        // the selection — must not fall through and edit the document underneath it. Keys that
        // dismiss a popup on purpose are left in the input so the editor handles them normally.
        return;
    }
    if !shortcuts_allowed(app, input) {
        return;
    }
    let owns_completion = app.lsp.owns_completion(app.active_path().as_deref());
    // Helix insert completion (Ctrl-x) arrives as a cut; it belongs to the server when owned.
    if owns_completion
        && app.session().is_some_and(|session| keys::helix_insert_completion_chord(input, session))
    {
        input.drop_cut();
        ask(app, lsp, "textDocument/completion", Map::new());
        return;
    }
    let modifiers = input.modifiers();
    let (command, shift, alt) = (modifiers.command, modifiers.shift, modifiers.alt);
    let pressed = |key| input.pressed(key);
    let consume = |key| input.consume(key);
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
        ask(app, lsp, method, Map::new());
        consume(egui::Key::F12);
    } else if command && shift && pressed(egui::Key::Space) {
        // Signature help is also requested automatically after an opening parenthesis or comma.
        ask(app, lsp, "textDocument/signatureHelp", Map::new());
        consume(egui::Key::Space);
    } else if command && pressed(egui::Key::K) {
        ask(app, lsp, "textDocument/hover", Map::new());
        consume(egui::Key::K);
    } else if owns_completion && command && pressed(egui::Key::Space) {
        ask(app, lsp, "textDocument/completion", Map::new());
        consume(egui::Key::Space);
    } else if command && shift && pressed(egui::Key::I) {
        request_format(app, lsp);
        consume(egui::Key::I);
    } else if command && pressed(egui::Key::Period) {
        request_code_actions(app, lsp);
        consume(egui::Key::Period);
    } else if pressed(egui::Key::F2) {
        consume(egui::Key::F2);
        crate::lsp::rename::start(app, lsp);
    }
}

fn request_format(app: &mut App, lsp: &mut LspSession) {
    let selected = app
        .state
        .get(app.active)
        .and_then(|s| s.edit.editor.as_ref())
        .and_then(|d| d.selection())
        .is_some_and(|(from, to)| from != to);
    let method = if selected { "textDocument/rangeFormatting" } else { "textDocument/formatting" };
    ask(app, lsp, method, Map::new());
}

fn request_code_actions(app: &mut App, lsp: &mut LspSession) {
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
    ask(app, lsp, "textDocument/codeAction", extra);
}

fn ask(app: &mut App, lsp: &mut LspSession, method: &str, extra: Map<String, Value>) {
    if edit::request_at(app, lsp, method, extra).is_none() {
        app.lsp.say(t("lsp-notice-no-server"), false);
    }
}

/// Returns true when the event belongs to the popup and must not reach the editor.
fn popup_keys(app: &mut App, lsp: &mut LspSession, input: &InputFacts<'_>) -> bool {
    match popup_action(&mut lsp.popup, input, lsp.hover_card) {
        PopupOutcome::Swallow => true,
        PopupOutcome::PassThrough => false,
        PopupOutcome::Activate(selected) => {
            activate(app, lsp, selected);
            true
        }
    }
}

/// Apply the selected popup row. Shared by keyboard activation and mouse clicks.
pub(crate) fn activate(app: &mut App, lsp: &mut LspSession, selected: usize) {
    crate::lsp::snippet::finish(app, lsp);
    let Some(popup) = lsp.popup.take() else { return };
    lsp.completion_request = None;
    lsp.completion_typing = None;
    let Some(item) = popup.items.get(selected).cloned() else { return };
    match popup.kind {
        PopupKind::Completion => completion::accept(app, lsp, &item, popup.origin.as_deref()),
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
                    let owner = lsp.id;
                    app.lsp.clients[ctx.client].request_for(
                        "codeAction/resolve",
                        action,
                        &ctx.path,
                        owner,
                    );
                } else {
                    app.lsp.say(t("lsp-notice-no-server"), false);
                }
            } else if let Some(command) = item.command {
                let path = popup
                    .origin
                    .unwrap_or_else(|| app.file_path_of(app.active).unwrap_or_default());
                completion::send_command(app, lsp, &path, &command);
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

pub(crate) fn draw(app: &mut App, ctx: &egui::Context) {
    let _ = app.with_lsp_session(|app, lsp| draw_in(app, lsp, ctx));
}

fn draw_in(app: &mut App, lsp: &mut LspSession, ctx: &egui::Context) {
    panel::draw_panel(app, lsp, ctx);
    resolve::resolve_selected(app, lsp);
    let pointer_hover = lsp.hover_active.is_some()
        && matches!(lsp.popup.as_ref(), Some(popup) if matches!(popup.kind, PopupKind::Hover));
    let anchor = if pointer_hover {
        lsp.hover_anchor.map(|at| at + egui::vec2(12.0, 14.0)).or(app.lsp.anchor)
    } else {
        app.lsp.anchor
    };
    let hover_visible =
        matches!(lsp.popup.as_ref(), Some(popup) if matches!(popup.kind, PopupKind::Hover));
    let fresh = lsp.hover_scroll_fresh;
    let drawn = match &lsp.popup {
        Some(popup) => {
            popup_window(popup, ctx, anchor, fresh, &mut lsp.popup_footprint, &mut lsp.popup_list)
        }
        None => {
            crate::view::lsp_windows::forget_list_view(&mut lsp.popup_list);
            PopupDraw { chosen: None, hover_rect: None }
        }
    };
    if hover_visible {
        lsp.hover_scroll_fresh = false;
    }
    lsp.hover_card = if pointer_hover { drawn.hover_rect } else { None };
    if let Some(index) = drawn.chosen {
        activate(app, lsp, index);
        return;
    }
    if lsp.popup.is_none()
        && let Some(help) = &lsp.signature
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
