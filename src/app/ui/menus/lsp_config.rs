//! Language-service controls inside the default configuration popup.

use super::Glyph;
use crate::*;

impl App {
    /// The default configuration popup's language-service block: one enable switch,
    /// a two-state started marker, and a gear that opens the current language's options.
    pub(super) fn lsp_config_section(&mut self, ui: &mut egui::Ui) {
        let Some(snapshot) = crate::lsp::active_snapshot(self) else { return };
        let language = snapshot.language.clone();
        if self.lsp.command_language.as_deref() != Some(language.as_str()) {
            self.lsp.command_draft = self
                .lsp
                .config
                .servers
                .get(&language)
                .cloned()
                .unwrap_or_else(|| snapshot.command.clone());
            self.lsp.command_language = Some(language.clone());
        }
        ui.separator();
        let approved =
            self.lsp.config.is_approved(&snapshot.root, &snapshot.language, &snapshot.command);
        let started =
            self.lsp.config.enabled
                && self.lsp.clients.iter().any(|client| {
                    client.root == snapshot.root && client.language == snapshot.language
                });
        let mut toggle_gear = false;
        ui.horizontal(|ui| {
            ui.label(i18n::t("view-language-services"));
            let state = if started {
                i18n::t("lsp-config-running")
            } else if self.lsp.config.enabled && !approved {
                i18n::t("lsp-status-needs-approval")
            } else {
                i18n::t("lsp-config-stopped")
            };
            ui.label(egui::RichText::new(state).size(11.5).color(crate::theme::text3()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let gear = ui.button("⚙").on_hover_text(i18n::t("view-language-services"));
                if gear.clicked() {
                    toggle_gear = true;
                }
            });
        });
        if toggle_gear {
            self.lsp.sheet_open = !self.lsp.sheet_open;
        }
        let mut enabled = self.lsp.config.enabled;
        if Self::menu_row_icon(
            ui,
            enabled.then_some(Glyph::Check),
            &i18n::t("lsp-panel-enable"),
            "",
        ) {
            enabled = !enabled;
            self.lsp.config.enabled = enabled;
            self.lsp.config.save();
            if !enabled {
                self.lsp.disable();
            }
        }
        // The global switch alone never authorises a project. Offer that explicit choice here,
        // where the switch lives, instead of leaving the reader to find the status-strip panel.
        if enabled && !approved {
            if ui.button(i18n::t("lsp-panel-approve")).clicked() {
                self.lsp.config.approve(&snapshot.root, &snapshot.language, &snapshot.command);
                self.lsp.config.save();
            }
            ui.add(
                egui::Label::new(
                    egui::RichText::new(i18n::t("lsp-panel-trust"))
                        .size(11.0)
                        .color(crate::theme::text3()),
                )
                .wrap(),
            );
        }
        if self.lsp.sheet_open {
            self.lsp_settings_sheet(ui, &snapshot);
        }
    }

    /// The gear sheet: per-language source/command and the global LSP switches.
    fn lsp_settings_sheet(&mut self, ui: &egui::Ui, snapshot: &crate::lsp::Snapshot) {
        let language = snapshot.language.clone();
        let root = snapshot.root.clone();
        let ctx = ui.ctx().clone();
        let pos = egui::pos2((ui.max_rect().left() - 300.0).max(8.0), ui.min_rect().top());
        let sheet = egui::Window::new("lsp-settings-sheet")
            .id(egui::Id::unique("silens-lsp-settings-sheet"))
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .default_width(280.0)
            .max_width(300.0)
            .fixed_pos(pos)
            .order(egui::Order::Foreground)
            .show(&ctx, |ui| {
                ui.set_width(268.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(i18n::t("view-language-services")).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("×").clicked() {
                            self.lsp.sheet_open = false;
                        }
                    });
                });
                ui.separator();
                let mut custom = self.lsp.config.servers.contains_key(&language);
                ui.label(i18n::t("lsp-config-source"));
                ui.horizontal(|ui| {
                    if ui.selectable_label(!custom, i18n::t("lsp-config-option-auto")).clicked()
                        && custom
                    {
                        custom = false;
                        self.lsp.stop(&root, &language);
                        self.lsp.config.servers.remove(&language);
                        self.lsp.config.save();
                        self.lsp.command_draft =
                            self.lsp.config.command(&language).unwrap_or_default();
                    }
                    if ui.selectable_label(custom, i18n::t("lsp-config-option-custom")).clicked()
                        && !custom
                    {
                        custom = true;
                        self.lsp.command_draft =
                            self.lsp.config.choose_custom_command(&language, &snapshot.command);
                        self.lsp.config.save();
                    }
                });
                if custom {
                    ui.label(
                        egui::RichText::new(snapshot.command.clone())
                            .size(11.0)
                            .color(crate::theme::text3()),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut self.lsp.command_draft)
                            .desired_width(ui.available_width())
                            .hint_text(i18n::t("lsp-config-command")),
                    );
                    let trimmed = self.lsp.command_draft.trim().to_owned();
                    let changed = !trimmed.is_empty()
                        && self.lsp.config.servers.get(&language).map(String::as_str)
                            != Some(trimmed.as_str());
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add_enabled(
                                    changed,
                                    egui::Button::new(i18n::t("lsp-config-apply")),
                                )
                                .clicked()
                            {
                                self.lsp.stop(&root, &language);
                                self.lsp.config.servers.insert(language.clone(), trimmed);
                                self.lsp.config.save();
                            }
                        });
                    });
                }
                ui.separator();
                let mut inlay = self.lsp.config.inlay_hints;
                if ui
                    .checkbox(&mut inlay, i18n::t("lsp-panel-inlay-hints"))
                    .on_hover_text(i18n::t("lsp-panel-inlay-hints-hint"))
                    .changed()
                {
                    self.lsp.config.inlay_hints = inlay;
                    self.lsp.config.save();
                    self.lsp.inlay.clear();
                    self.lsp.inlay_at.clear();
                    for client in &mut self.lsp.clients {
                        client.forget_inlay_hints();
                    }
                }
                let mut semantic = self.lsp.config.semantic_colors;
                if ui
                    .checkbox(&mut semantic, i18n::t("lsp-panel-semantic-colors"))
                    .on_hover_text(i18n::t("lsp-panel-semantic-colors-hint"))
                    .changed()
                {
                    self.lsp.config.semantic_colors = semantic;
                    self.lsp.config.save();
                    if semantic {
                        self.lsp.refresh_semantic();
                    } else {
                        self.lsp.semantic.clear();
                    }
                }
                let mut on_type = self.lsp.config.on_type_formatting;
                if ui
                    .checkbox(&mut on_type, i18n::t("lsp-panel-on-type-formatting"))
                    .on_hover_text(i18n::t("lsp-panel-on-type-formatting-hint"))
                    .changed()
                {
                    self.lsp.config.on_type_formatting = on_type;
                    self.lsp.config.save();
                }
            });
        self.lsp.sheet_rect = sheet.map_or(egui::Rect::NOTHING, |inner| inner.response.rect);
    }
}
