//! The language-services panel: a neutral view that draws service facts and reports the
//! choices the reader made. The host gathers the facts and applies the returned actions.

use std::path::{Path, PathBuf};

use crate::i18n::{Val, t, tf};
use crate::lsp::{Diagnostic, Status};

#[path = "lsp_panel_layout.rs"]
mod layout;
use layout::{diagnostics_height, limits};
#[path = "lsp_panel_text.rs"]
mod text;
pub(crate) use text::failure_log;
use text::{detail, failure_details, severity_key, status_key};

/// The facts one frame of the panel is drawn from.
pub(crate) struct PanelModel<'a> {
    pub(crate) open: bool,
    pub(crate) enabled: bool,
    pub(crate) inlay_hints: bool,
    pub(crate) semantic_colors: bool,
    pub(crate) on_type_formatting: bool,
    /// Language, root and server command of the active document, when one can be served.
    pub(crate) target: Option<PanelTarget<'a>>,
    /// Whether the active tab has a path; diagnostics belong to that path.
    pub(crate) has_path: bool,
    pub(crate) diagnostics: &'a [Diagnostic],
}

/// The project row of the panel: which server would run for the active document, and how far
/// it has got.
pub(crate) struct PanelTarget<'a> {
    pub(crate) language: &'a str,
    pub(crate) root: &'a Path,
    pub(crate) command: &'a str,
    pub(crate) approved: bool,
    pub(crate) running: bool,
    pub(crate) down: bool,
    pub(crate) failed_start: Option<&'a str>,
    pub(crate) status: Option<PanelStatusLine<'a>>,
}

pub(crate) struct PanelStatusLine<'a> {
    pub(crate) status: Status,
    pub(crate) message: &'a str,
    pub(crate) log_line: Option<&'a str>,
}

/// A choice the reader made while the panel was on screen.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum PanelAction {
    SetEnabled(bool),
    SetInlayHints(bool),
    SetSemanticColors(bool),
    SetOnTypeFormatting(bool),
    Approve,
    Start,
    Stop,
    Retry,
    GoToCurrent { from: usize, to: usize },
    GoToRelated { path: Option<PathBuf>, line: usize, column: usize },
    QuickFix(serde_json::Value),
}

/// What the panel asks its host to do after drawing: keep or close the window and run the
/// actions in the order they were chosen.
pub(crate) struct PanelOutcome {
    pub(crate) open: bool,
    pub(crate) actions: Vec<PanelAction>,
}

/// Draw the panel for one frame. Nothing here changes a document, a config or a server; the
/// caller applies the returned actions after the borrow of the model ends.
pub(crate) fn draw(ctx: &egui::Context, model: &PanelModel<'_>) -> PanelOutcome {
    let mut open = model.open;
    let mut actions = Vec::new();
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
            let mut enabled = model.enabled;
            if ui.checkbox(&mut enabled, t("lsp-panel-enable")).changed() {
                actions.push(PanelAction::SetEnabled(enabled));
            }
            if enabled {
                let mut inlay = model.inlay_hints;
                if ui
                    .checkbox(&mut inlay, t("lsp-panel-inlay-hints"))
                    .on_hover_text(t("lsp-panel-inlay-hints-hint"))
                    .changed()
                {
                    actions.push(PanelAction::SetInlayHints(inlay));
                }
                let mut semantic = model.semantic_colors;
                if ui
                    .checkbox(&mut semantic, t("lsp-panel-semantic-colors"))
                    .on_hover_text(t("lsp-panel-semantic-colors-hint"))
                    .changed()
                {
                    actions.push(PanelAction::SetSemanticColors(semantic));
                }
                let mut on_type = model.on_type_formatting;
                if ui
                    .checkbox(&mut on_type, t("lsp-panel-on-type-formatting"))
                    .on_hover_text(t("lsp-panel-on-type-formatting-hint"))
                    .changed()
                {
                    actions.push(PanelAction::SetOnTypeFormatting(on_type));
                }
            }
            let Some(target) = &model.target else {
                ui.label(t("lsp-panel-open-editable"));
                return;
            };
            let root = target.root.display().to_string();
            let target_line = tf(
                "lsp-panel-target",
                &[("language", Val::Text(target.language)), ("project", Val::Str(root))],
            );
            for part in target_line.split(" · ") {
                detail(ui, part);
            }
            let command = tf("lsp-panel-command", &[("command", Val::Text(target.command))]);
            detail(ui, &command);
            // Nothing in the project row may start or authorise a server while the global
            // switch is off, including a project that was approved during an earlier session.
            if enabled {
                if !target.approved {
                    if ui.button(t("lsp-panel-approve")).clicked() {
                        actions.push(PanelAction::Approve);
                    }
                } else if target.running {
                    let label =
                        if target.down { t("lsp-panel-retry") } else { t("lsp-panel-stop") };
                    if ui.button(label).clicked() {
                        actions.push(if target.down {
                            PanelAction::Retry
                        } else {
                            PanelAction::Stop
                        });
                    }
                } else if target.failed_start.is_some() {
                    if ui.button(t("lsp-panel-retry")).clicked() {
                        actions.push(PanelAction::Start);
                    }
                } else if ui.button(t("lsp-panel-start")).clicked() {
                    actions.push(PanelAction::Start);
                }
            }
            if let Some(message) = target.failed_start {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(tf(
                            "lsp-panel-start-failed",
                            &[("message", Val::Text(message))],
                        ))
                        .color(crate::theme::error())
                        .size(11.0),
                    )
                    .wrap(),
                );
            }
            if let Some(line) = &target.status {
                let status = t(status_key(line.status));
                let text = if line.message.trim().is_empty() {
                    tf("lsp-panel-status", &[("status", Val::Text(&status))])
                } else {
                    tf(
                        "lsp-panel-status-message",
                        &[("status", Val::Text(&status)), ("message", Val::Text(line.message))],
                    )
                };
                let mut text = egui::RichText::new(text).size(11.5);
                if line.status == Status::Failed {
                    text = text.color(crate::theme::error());
                }
                ui.add(egui::Label::new(text).wrap());
                // Server stderr is retained for a failure report. A healthy server commonly
                // logs benign warnings while watching files; surfacing those here makes a
                // ready service look broken and turns the quiet panel into a console.
                if let Some(log_line) = line.log_line {
                    failure_details(ui, target.root, target.language, log_line);
                }
            }
            ui.separator();
            ui.label(tf(
                "lsp-panel-diagnostics",
                &[("count", Val::Num(model.diagnostics.len() as f64))],
            ));
            if !model.diagnostics.is_empty() && model.has_path {
                // The list is the only scroller. Keep the header and footer in sight and
                // give the diagnostics whatever vertical room is left in the window.
                let list_height = diagnostics_height(max_height);
                egui::ScrollArea::vertical()
                    .id_salt("lsp-diagnostics")
                    .max_height(list_height)
                    .show(ui, |ui| {
                        for d in model.diagnostics {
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
                                    actions.push(PanelAction::GoToCurrent {
                                        from: d.start_byte,
                                        to: d.end_byte.max(d.start_byte),
                                    });
                                }
                                if let Some(raw) = &d.raw
                                    && ui.small_button(t("lsp-panel-quick-fix")).clicked()
                                {
                                    actions.push(PanelAction::QuickFix(raw.clone()));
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
                                    actions.push(PanelAction::GoToRelated {
                                        path: related.path.clone(),
                                        line: related.line,
                                        column: related.column,
                                    });
                                }
                            }
                        }
                    });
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
    PanelOutcome { open, actions }
}

#[cfg(test)]
#[path = "lsp_panel_tests.rs"]
mod tests;
