//! The settings page: the one place that edits the window's own preferences.
//!
//! It is deliberately thin: every control goes through the same setter the menus use and
//! saves the same `settings.conf`.  Nothing here is a second configuration store.

use super::settings_controls::{dropdown, dropdown_open, field_control};
use crate::settings::settings::fields::{self, Field, FieldId};
use crate::settings::{KeyMode, Settings};
use crate::*;

#[path = "settings_escape.rs"]
mod settings_escape;
#[derive(Default)]
pub(crate) struct SettingsPage {
    pub(crate) open: bool,
    pub(crate) confirm_defaults: bool,
    pub(crate) status: Option<String>,
    pub(crate) recording: Option<&'static str>,
    pub(crate) pending_shortcut: Option<super::settings_shortcuts::ShortcutPrompt>,
    pub(crate) watch: super::settings_watch::Watch,
    pub(crate) diagnostics: Vec<crate::settings::settings::Problem>,
}
impl App {
    /// The two settings commands act on values, never on the menu itself.
    pub(crate) fn settings_action(&mut self, action: Action) {
        match action {
            Action::ReloadSettings => {
                if self.reload_settings() {
                    self.notice_info(i18n::t("save-settings-reloaded"));
                } else {
                    self.notice_info(i18n::t("settings-reload-failed"));
                }
            }
            Action::RestoreDefaultSettings => {
                self.open_settings();
                self.settings_page.confirm_defaults = true;
            }
            _ => {}
        }
    }

    /// Draw the body of the `设置` file. It has no page chrome of its own: the tab already
    /// provides the title and the menus above the window provide reload and restore.
    pub(crate) fn settings_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        super::settings_watch::poll(self, ctx);
        let recorded_key = super::settings_shortcuts::capture(self, ctx);
        let list_has_escape = dropdown_open(ctx);
        let mut theme_changed = false;
        if self.settings_page.confirm_defaults {
            ui.label(i18n::t("settings-restore-confirm"));
            ui.horizontal(|ui| {
                if ui.button(i18n::t("settings-restore-yes")).clicked() {
                    self.restore_default_settings(ctx);
                }
                if ui.button(i18n::t("cancel-esc")).clicked() {
                    self.settings_page.confirm_defaults = false;
                }
            });
            ui.add_space(6.0);
        }
        if let Some(status) = &self.settings_page.status {
            ui.colored_label(theme::active().text2, status);
        }
        super::settings_diagnostics::show(ui, &self.settings_page.diagnostics);

        egui::ScrollArea::vertical()
            .id_salt("settings-scroll")
            .auto_shrink([false, false])
            .animated(false)
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_max_width(620.0);
                    for group in fields::GROUPS {
                        ui.add_space(8.0);
                        ui.strong(i18n::t(group));
                        super::settings_note::group(ui, group);
                        for field in
                            fields::ALL.iter().filter(|field| fields::group_of(field.id) == group)
                        {
                            declared_row(self, ui, ctx, field, &mut theme_changed);
                        }
                        if group == "settings-group-keys" {
                            keymode_row(self, ui);
                            super::settings_shortcuts::rows(self, ui);
                        }
                    }
                    super::settings_config::rows(self, ui);
                    super::settings_note::guide(ui);
                });
            });

        if theme_changed {
            let choice = theme::Choice::from_settings(&self.settings);
            theme::use_choice(ctx, &choice);
            self.render = None;
            self.settings.save();
        }
        if settings_escape::closes_page(self, ctx, recorded_key, list_has_escape) {
            self.close_settings();
        }
    }
    fn apply_field_change(&mut self, id: FieldId, ctx: &egui::Context, theme_changed: &mut bool) {
        match id {
            FieldId::Theme => {
                self.settings.theme_name = None;
                *theme_changed = true;
            }
            FieldId::ThemeName => *theme_changed = true,
            FieldId::FontSize => self.set_body_size(self.settings.font_size.round()),
            FieldId::Font => self
                .set_family(crate::app::typography::Family::from_code(self.settings.font as f32)),
            FieldId::Wrap => {
                if self.settings.wrap
                    && let Some(state) = self.state.get_mut(self.active)
                {
                    state.view.nowrap = false;
                }
                self.typography_changed = true;
            }
            FieldId::Lang => {
                i18n::set_locale(i18n::resolve(&self.settings.lang));
                self.fonts_dirty = true;
                self.typography_changed = true;
            }
            FieldId::Brightness => self.set_brightness(self.settings.brightness, ctx),
            FieldId::Renderer => {
                self.typography_changed = true;
            }
            FieldId::FontFile => {
                self.fonts_dirty = true;
                self.typography_changed = true;
            }
            FieldId::SidebarOpen => {
                self.sidebar_open = self.settings.sidebar_open;
                self.typography_changed = true;
            }
            FieldId::SidebarWidth => {
                self.sidebar_width = self.settings.sidebar_width;
                self.typography_changed = true;
            }
            _ => self.typography_changed = true,
        }
    }

    /// Rewrite the one settings file from the program's defaults, keeping the interface language
    /// the reader is actually using.  The previous file is kept once as `settings.conf.bak`.
    pub(crate) fn restore_default_settings(&mut self, ctx: &egui::Context) {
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

/// One row from the declaration table: value, write, side effects, and the per-field reset.
fn declared_row(
    app: &mut App, ui: &mut egui::Ui, ctx: &egui::Context, field: &Field, theme_changed: &mut bool,
) {
    let label = i18n::t(field.label_key());
    let mut value = fields::read(field, &app.settings);
    let mut changed = field_control(ui, field, &label, &mut value, false);
    let default = fields::read(field, &Settings::default_for(i18n::current()));
    if changed {
        changed = fields::write(field, &mut app.settings, value);
    }
    if changed {
        app.apply_field_change(field.id, ctx, theme_changed);
    }
    // The new renderer is stored at once, but the running frame keeps its graphics context.
    // Say so on the row itself and keep saying it after the change frame has gone.
    if field.id == FieldId::Renderer {
        ui.small(i18n::t("settings-restart-note"));
    }
    if fields::read(field, &app.settings) != default
        && ui.small_button(i18n::t("settings-reset-one")).clicked()
        && fields::write(field, &mut app.settings, default)
    {
        app.apply_field_change(field.id, ctx, theme_changed);
    }
}

fn keymode_row(app: &mut App, ui: &mut egui::Ui) {
    let modes = [KeyMode::Normal, KeyMode::Helix];
    let labels: Vec<String> = modes.iter().map(|mode| keymode_label(*mode)).collect();
    let selected = modes.iter().position(|mode| *mode == app.settings.key_mode);
    let current = keymode_label(app.settings.key_mode);
    let owner = egui::Id::unique("settings-keymode");
    let mut chosen = None;
    ui.horizontal(|ui| {
        ui.label(i18n::t("view-keymode"));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            chosen = dropdown(ui, owner, &current, &labels, selected, false);
        });
    });
    if let Some(index) = chosen
        && let Some(mode) = modes.get(index)
        && *mode != app.settings.key_mode
    {
        app.settings.key_mode = *mode;
        app.typography_changed = true;
    }
}

fn keymode_label(mode: KeyMode) -> String {
    match mode {
        KeyMode::Normal => i18n::t("view-keymode-normal"),
        KeyMode::Helix => "Helix".to_owned(),
    }
}
#[cfg(test)]
#[path = "settings_page_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "settings_actions_tests.rs"]
mod action_tests;
