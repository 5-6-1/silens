//! The language-services panel: consent, server controls and diagnostics.

use super::super::client::Status;
use super::super::{active_snapshot, documents};
use crate::App;
use crate::i18n::{Val, t, tf};
#[path = "panel_layout.rs"]
mod layout;
use layout::{Jump, diagnostics_height, limits};

#[path = "panel_text.rs"]
mod text;
use text::{detail, failure_log, severity_key, status_key};

pub(super) fn draw_panel(app: &mut App, ctx: &egui::Context) {
    let mut open = app.lsp.panel_open;
    let (max_width, max_height) = limits(&ctx.viewport_rect());
    egui::Window::new(t("view-language-services"))
        .open(&mut open)
        .collapsible(false)
        .default_width(430.0)
        .max_width(max_width)
        .max_height(max_height)
        .anchor(egui::Align2::RIGHT_TOP, [-16.0, 96.0])
        .show(ctx, |ui| {
            ui.label(t("lsp-panel-intro"));
            ui.label(
                egui::RichText::new(t("lsp-panel-trust")).size(11.0).color(crate::theme::text3()),
            );
            ui.separator();
            let mut enabled = app.lsp.config.enabled;
            if ui.checkbox(&mut enabled, t("lsp-panel-enable")).changed() {
                app.lsp.config.enabled = enabled;
                app.lsp.config.save();
                if !enabled {
                    app.lsp.disable();
                }
            }
            if enabled {
                let mut inlay = app.lsp.config.inlay_hints;
                if ui
                    .checkbox(&mut inlay, t("lsp-panel-inlay-hints"))
                    .on_hover_text(t("lsp-panel-inlay-hints-hint"))
                    .changed()
                {
                    app.lsp.config.inlay_hints = inlay;
                    app.lsp.config.save();
                    app.lsp.inlay.clear();
                    app.lsp.inlay_at.clear();
                    for client in &mut app.lsp.clients {
                        client.forget_inlay_hints();
                    }
                }
                let mut semantic = app.lsp.config.semantic_colors;
                if ui
                    .checkbox(&mut semantic, t("lsp-panel-semantic-colors"))
                    .on_hover_text(t("lsp-panel-semantic-colors-hint"))
                    .changed()
                {
                    app.lsp.config.semantic_colors = semantic;
                    app.lsp.config.save();
                    if semantic {
                        app.lsp.refresh_semantic();
                    } else {
                        app.lsp.semantic.clear();
                    }
                }
                let mut on_type = app.lsp.config.on_type_formatting;
                if ui
                    .checkbox(&mut on_type, t("lsp-panel-on-type-formatting"))
                    .on_hover_text(t("lsp-panel-on-type-formatting-hint"))
                    .changed()
                {
                    app.lsp.config.on_type_formatting = on_type;
                    app.lsp.config.save();
                }
            }
            let path = app.file_path_of(app.active);
            let Some(snapshot) = active_snapshot(app) else {
                ui.label(t("lsp-panel-open-editable"));
                return;
            };
            let target = tf(
                "lsp-panel-target",
                &[
                    ("language", Val::Text(&snapshot.language)),
                    ("project", Val::Str(snapshot.root.display().to_string())),
                ],
            );
            for part in target.split(" · ") {
                detail(ui, part);
            }
            let command = tf("lsp-panel-command", &[("command", Val::Text(&snapshot.command))]);
            detail(ui, &command);
            let approved =
                app.lsp.config.is_approved(&snapshot.root, &snapshot.language, &snapshot.command);
            let running = app
                .lsp
                .clients
                .iter()
                .any(|c| c.root == snapshot.root && c.language == snapshot.language);
            let failed = app
                .lsp
                .failed_starts
                .iter()
                .any(|f| f.root == snapshot.root && f.language == snapshot.language);
            // Nothing in the project row may start or authorise a server while the global
            // switch is off, including a project that was approved during an earlier session.
            if enabled {
                if !approved {
                    if ui.button(t("lsp-panel-approve")).clicked() {
                        app.lsp.config.approve(
                            &snapshot.root,
                            &snapshot.language,
                            &snapshot.command,
                        );
                        app.lsp.config.save();
                    }
                } else if running {
                    let down = app.lsp.clients.iter().any(|c| {
                        c.root == snapshot.root
                            && c.language == snapshot.language
                            && c.status == Status::Failed
                    });
                    let label = if down { t("lsp-panel-retry") } else { t("lsp-panel-stop") };
                    if ui.button(label).clicked() {
                        app.lsp.stop(&snapshot.root, &snapshot.language);
                        if down {
                            app.lsp.start(&snapshot.root, &snapshot.language, &snapshot.command);
                        }
                    }
                } else if failed {
                    if ui.button(t("lsp-panel-retry")).clicked() {
                        app.lsp.start(&snapshot.root, &snapshot.language, &snapshot.command);
                    }
                } else if ui.button(t("lsp-panel-start")).clicked() {
                    app.lsp.start(&snapshot.root, &snapshot.language, &snapshot.command);
                }
            }
            if let Some(failure) = app
                .lsp
                .failed_starts
                .iter()
                .find(|f| f.root == snapshot.root && f.language == snapshot.language)
            {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(tf(
                            "lsp-panel-start-failed",
                            &[("message", Val::Text(&failure.message))],
                        ))
                        .color(crate::theme::error())
                        .size(11.0),
                    )
                    .wrap(),
                );
            }
            if let Some(client) = app
                .lsp
                .clients
                .iter()
                .find(|c| c.root == snapshot.root && c.language == snapshot.language)
            {
                let status = t(status_key(client.status));
                let line = if client.message.trim().is_empty() {
                    tf("lsp-panel-status", &[("status", Val::Text(&status))])
                } else {
                    tf(
                        "lsp-panel-status-message",
                        &[("status", Val::Text(&status)), ("message", Val::Text(&client.message))],
                    )
                };
                let failure = client.status == Status::Failed;
                let mut text = egui::RichText::new(line).size(11.5);
                if failure {
                    text = text.color(crate::theme::error());
                }
                ui.add(egui::Label::new(text).wrap());
                // Server stderr is retained for a failure report. A healthy server commonly
                // logs benign warnings while watching files; surfacing those here makes a
                // ready service look broken and turns the quiet panel into a console.
                if let Some(line) = failure_log(client.status, &client.log) {
                    ui.label(
                        egui::RichText::new(line)
                            .monospace()
                            .size(10.5)
                            .color(crate::theme::text3()),
                    );
                }
            }
            ui.separator();
            let diagnostics =
                path.as_ref().and_then(|p| app.lsp.diagnostics.get(p)).cloned().unwrap_or_default();
            ui.label(tf("lsp-panel-diagnostics", &[("count", Val::Num(diagnostics.len() as f64))]));
            let mut go = None;
            let mut quick_fix = None;
            if !diagnostics.is_empty() && path.is_some() {
                // The list is the only scroller. Keep the header and footer in sight and
                // give the diagnostics whatever vertical room is left in the window.
                let list_height = diagnostics_height(max_height);
                egui::ScrollArea::vertical()
                    .id_salt("lsp-diagnostics")
                    .max_height(list_height)
                    .show(ui, |ui| {
                        for d in &diagnostics {
                            let mut label = format!(
                                "{}:{} [{}] {}",
                                d.line + 1,
                                d.column + 1,
                                t(severity_key(d.severity)),
                                d.message
                            );
                            if !d.source.is_empty() {
                                label.push(' ');
                                label.push_str(&d.source);
                            }
                            let code = d.code_label();
                            if !code.is_empty() {
                                label.push_str(&format!(" [{code}]"));
                            }
                            if d.is_unnecessary() {
                                label.push_str(" · unnecessary");
                            } else if d.is_deprecated() {
                                label.push_str(" · deprecated");
                            }
                            let colour = if d.is_error() {
                                crate::theme::error()
                            } else if d.is_warning() {
                                crate::theme::text2()
                            } else {
                                crate::theme::text3()
                            };
                            ui.horizontal(|ui| {
                                let response = ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(label).color(colour).size(11.5),
                                    )
                                    .truncate()
                                    .sense(egui::Sense::click()),
                                );
                                let mut hover = d.message.clone();
                                if let Some(href) = &d.code_href {
                                    hover.push('\n');
                                    hover.push_str(href);
                                }
                                if response.on_hover_text(hover).clicked() {
                                    go = Some(Jump::Current(
                                        d.start_byte,
                                        d.end_byte.max(d.start_byte),
                                    ));
                                }
                                if d.raw.is_some()
                                    && ui.small_button(t("lsp-panel-quick-fix")).clicked()
                                {
                                    quick_fix = d.raw.clone();
                                }
                            });
                            for related in &d.related {
                                let name = related
                                    .path
                                    .as_ref()
                                    .and_then(|p| p.file_name())
                                    .map(|n| n.to_string_lossy().into_owned())
                                    .unwrap_or_default();
                                let where_ = if name.is_empty() {
                                    format!("{}:{}", related.line + 1, related.column + 1)
                                } else {
                                    format!("{}:{}:{}", name, related.line + 1, related.column + 1)
                                };
                                let text = format!("  ↳ {} — {}", related.message, where_);
                                if ui
                                    .add(
                                        egui::Label::new(
                                            egui::RichText::new(text)
                                                .color(crate::theme::text3())
                                                .size(11.0),
                                        )
                                        .truncate()
                                        .sense(egui::Sense::click()),
                                    )
                                    .on_hover_text(&related.message)
                                    .clicked()
                                {
                                    go = Some(Jump::Related(
                                        related.path.clone(),
                                        related.line,
                                        related.column,
                                    ));
                                }
                            }
                        }
                    });
            }
            if let Some(quick_fix) = quick_fix {
                let mut extra = serde_json::Map::new();
                extra.insert(
                    "context".to_owned(),
                    serde_json::json!({"diagnostics": [quick_fix], "only": ["quickfix"]}),
                );
                super::ask(app, "textDocument/codeAction", extra);
            }
            match go {
                Some(Jump::Current(from, to)) => {
                    if let Some(active) =
                        app.state.get_mut(app.active).and_then(|s| s.edit.editor.as_mut())
                    {
                        let from = from.min(active.len());
                        let to = to.min(active.len()).max(from);
                        active.move_caret(from, false);
                        if to > from {
                            active.move_caret(to, true);
                        }
                    }
                }
                Some(Jump::Related(target, line, column)) => {
                    let source = target.clone().unwrap_or_else(|| path.clone().unwrap_or_default());
                    let text = if target.as_deref() == path.as_deref() {
                        app.state
                            .get(app.active)
                            .and_then(|s| s.edit.editor.as_ref())
                            .map(|d| d.text().into_owned())
                    } else {
                        std::fs::read_to_string(&source).ok()
                    };
                    if let Some(text) = text {
                        let byte = documents::offset_at(&text, line, column);
                        super::super::edit::jump(app, &source, byte);
                    }
                }
                None => {}
            }
            ui.label(
                egui::RichText::new(t("lsp-panel-shortcuts-1"))
                    .size(11.0)
                    .color(crate::theme::text3()),
            );
            ui.label(
                egui::RichText::new(t("lsp-panel-shortcuts-2"))
                    .size(11.0)
                    .color(crate::theme::text3()),
            );
        });
    app.lsp.panel_open = open;
}

#[cfg(test)]
#[path = "panel_tests.rs"]
mod tests;
