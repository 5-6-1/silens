//! The settings page: the one place that edits the window's own preferences.
//!
//! It is deliberately thin: every control goes through the same setter the menus use and
//! saves the same `settings.conf`.  Nothing here is a second configuration store.

use crate::settings::{KeyMode, Settings};
use crate::*;

#[derive(Default)]
pub(crate) struct SettingsPage {
    pub(crate) open: bool,
    pub(crate) query: String,
    pub(crate) confirm_defaults: bool,
    pub(crate) status: Option<String>,
}

impl App {
    /// The two settings commands act on values, never on the menu itself.
    pub(crate) fn settings_action(&mut self, action: Action) {
        match action {
            Action::ReloadSettings => {
                self.reload_settings();
                self.notice_info(i18n::t("save-settings-reloaded"));
            }
            Action::RestoreDefaultSettings => {
                self.open_settings();
                self.settings_page.confirm_defaults = true;
            }
            _ => {}
        }
    }

    pub(crate) fn settings_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let mut close = false;
        let mut reload = false;
        let mut ask_defaults = false;
        let mut theme_changed = false;
        ui.horizontal(|ui| {
            ui.heading(i18n::t("settings-title"));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("×").on_hover_text(i18n::t("cancel-esc")).clicked() {
                    close = true;
                }
                if ui.button(i18n::t("settings-restore")).clicked() {
                    ask_defaults = true;
                }
                if ui.button(i18n::t("settings-reload")).clicked() {
                    reload = true;
                }
            });
        });
        ui.add_space(4.0);
        ui.add(
            egui::TextEdit::singleline(&mut self.settings_page.query)
                .hint_text(i18n::t("settings-search"))
                .desired_width(280.0),
        );
        if self.settings_page.confirm_defaults {
            ui.add_space(6.0);
            ui.label(i18n::t("settings-restore-confirm"));
            ui.horizontal(|ui| {
                if ui.button(i18n::t("settings-restore-yes")).clicked() {
                    self.restore_default_settings(ctx);
                }
                if ui.button(i18n::t("cancel-esc")).clicked() {
                    self.settings_page.confirm_defaults = false;
                }
            });
        }
        if let Some(status) = &self.settings_page.status {
            ui.colored_label(theme::active().text2, status);
        }
        ui.separator();

        let query = self.settings_page.query.trim().to_lowercase();
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.set_max_width(620.0);
            let hit = |label: &str| query.is_empty() || label.to_lowercase().contains(&query);

            if hit("theme") || hit(i18n::t("view-theme").as_str()) {
                ui.label(i18n::t("view-theme"));
                let mut theme = self.settings.theme.clone();
                egui::ComboBox::from_id_salt("settings-theme")
                    .selected_text(theme_label(&theme))
                    .show_ui(ui, |ui| {
                        for code in ["system", "light", "dark"] {
                            if ui.selectable_label(theme == code, theme_label(code)).clicked() {
                                theme = code.to_owned();
                            }
                        }
                    });
                if theme != self.settings.theme {
                    self.settings.theme = theme;
                    self.settings.theme_name = None;
                    theme_changed = true;
                }
            }
            if hit("wrap") || hit(i18n::t("view-wrap").as_str()) {
                let mut wrap = self.settings.wrap;
                if ui.checkbox(&mut wrap, i18n::t("view-wrap")).changed() {
                    self.settings.wrap = wrap;
                    if wrap && let Some(state) = self.state.get_mut(self.active) {
                        state.view.nowrap = false;
                    }
                    self.typography_changed = true;
                }
            }
            if hit("size") || hit(i18n::t("view-size").as_str()) {
                let mut size = self.settings.font_size;
                ui.label(i18n::t("view-size"));
                let changed = ui
                    .add(
                        egui::Slider::new(
                            &mut size,
                            crate::configure::typography::SIZE_MIN
                                ..=crate::configure::typography::SIZE_MAX,
                        )
                        .step_by(1.0),
                    )
                    .changed();
                if changed {
                    self.set_body_size(size.round());
                }
            }
            if hit("brightness") || hit(i18n::t("view-brightness").as_str()) {
                let mut brightness = self.settings.brightness;
                ui.label(i18n::t("view-brightness"));
                let changed = ui
                    .add(egui::Slider::new(
                        &mut brightness,
                        theme::BRIGHTNESS_MIN..=theme::BRIGHTNESS_MAX,
                    ))
                    .changed();
                if changed {
                    self.set_brightness(brightness, ctx);
                }
            }
            if hit("language") || hit(i18n::t("view-language").as_str()) {
                ui.label(i18n::t("view-language"));
                let mut lang = self.settings.lang.clone();
                let label = if lang == "auto" {
                    i18n::t("view-language-auto")
                } else {
                    i18n::Locale::from_code(&lang)
                        .map(|locale| locale.name().to_owned())
                        .unwrap_or_else(|| lang.clone())
                };
                egui::ComboBox::from_id_salt("settings-language").selected_text(label).show_ui(
                    ui,
                    |ui| {
                        if ui
                            .selectable_label(lang == "auto", i18n::t("view-language-auto"))
                            .clicked()
                        {
                            lang = "auto".to_owned();
                        }
                        ui.separator();
                        for &locale in i18n::ALL {
                            if ui.selectable_label(lang == locale.code(), locale.name()).clicked() {
                                lang = locale.code().to_owned();
                            }
                        }
                    },
                );
                if lang != self.settings.lang {
                    self.settings.lang = lang;
                    i18n::set_locale(i18n::resolve(&self.settings.lang));
                    self.fonts_dirty = true;
                    self.typography_changed = true;
                }
            }
            if hit("key") || hit(i18n::t("view-keymode").as_str()) {
                ui.label(i18n::t("view-keymode"));
                let mut mode = self.settings.key_mode;
                egui::ComboBox::from_id_salt("settings-keymode")
                    .selected_text(match mode {
                        KeyMode::Normal => i18n::t("view-keymode-normal"),
                        KeyMode::Helix => "Helix".to_owned(),
                    })
                    .show_ui(ui, |ui| {
                        for choice in [KeyMode::Normal, KeyMode::Helix] {
                            let text = match choice {
                                KeyMode::Normal => i18n::t("view-keymode-normal"),
                                KeyMode::Helix => "Helix".to_owned(),
                            };
                            if ui.selectable_label(mode == choice, text).clicked() {
                                mode = choice;
                            }
                        }
                    });
                if mode != self.settings.key_mode {
                    self.settings.key_mode = mode;
                    self.typography_changed = true;
                }
            }
            if hit("tab") || hit("indent") {
                ui.label(i18n::t("settings-indentation"));
                let mut width = self.settings.tab_width;
                if ui
                    .add(egui::Slider::new(&mut width, 1..=16).text(i18n::t("settings-tab-width")))
                    .changed()
                {
                    self.settings.tab_width = width;
                    self.typography_changed = true;
                }
                let mut tabs = self.settings.indent_tabs;
                if ui.checkbox(&mut tabs, i18n::t("settings-indent-tabs")).changed() {
                    self.settings.indent_tabs = tabs;
                    self.typography_changed = true;
                }
            }
            if hit("large") || hit(i18n::t("view-large-file").as_str()) {
                let mut on = self.settings.auto_load_large;
                if ui.checkbox(&mut on, i18n::t("view-large-file")).changed() {
                    self.settings.auto_load_large = on;
                    self.settings.save();
                }
            }
            if hit("renderer") || hit("render") {
                let mut renderer = self.settings.renderer.clone();
                ui.label(i18n::t("settings-renderer"));
                egui::ComboBox::from_id_salt("settings-renderer")
                    .selected_text(renderer.clone())
                    .show_ui(ui, |ui| {
                        for name in ["auto", "wgpu", "glow", "software"] {
                            if ui.selectable_label(renderer == name, name).clicked() {
                                renderer = name.to_owned();
                            }
                        }
                    });
                if renderer != self.settings.renderer {
                    self.settings.renderer = renderer;
                    self.typography_changed = true;
                    ui.small(i18n::t("settings-restart-note"));
                }
            }
        });

        if theme_changed {
            let choice = theme::Choice::from_settings(&self.settings);
            theme::use_choice(ctx, &choice);
            self.render = None;
            self.settings.save();
        }
        if ask_defaults {
            self.settings_page.confirm_defaults = true;
        }
        if reload {
            self.reload_settings();
            self.settings_page.status = Some(i18n::t("settings-reloaded"));
        }
        if close {
            self.settings_page.open = false;
            self.focus_editor = true;
        }
    }

    /// Rewrite the one settings file from the program's defaults, keeping the interface language
    /// the reader is actually using.  The previous file is kept once as `settings.conf.bak`.
    fn restore_default_settings(&mut self, ctx: &egui::Context) {
        let fresh = Settings::default_for(i18n::current());
        if let Some(path) = crate::settings::path() {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::copy(&path, path.with_extension("conf.bak"));
        }
        fresh.save();
        self.reload_settings();
        self.settings_page.confirm_defaults = false;
        self.settings_page.status = Some(i18n::t("settings-restored"));
        let choice = theme::Choice::from_settings(&self.settings);
        theme::use_choice(ctx, &choice);
        self.render = None;
    }
}

fn theme_label(code: &str) -> String {
    match code {
        "light" => i18n::t("view-theme-light"),
        "dark" => i18n::t("view-theme-dark"),
        _ => i18n::t("view-theme-system"),
    }
}

#[cfg(test)]
#[path = "settings_page_tests.rs"]
mod tests;
