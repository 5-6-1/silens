//! The settings page: the one place that edits the window's own preferences.
//!
//! It is deliberately thin: every control goes through the same setter the menus use and
//! saves the same `settings.conf`.  Nothing here is a second configuration store.

use super::settings_search::{GROUPS, Hit, first_hit, group_of};
use crate::settings::settings::fields::{self, Field, FieldId, FieldKind, Value};
use crate::settings::{KeyMode, Settings};
use crate::*;

#[derive(Default)]
pub(crate) struct SettingsPage {
    pub(crate) open: bool,
    pub(crate) query: String,
    pub(crate) category: Option<&'static str>,
    pub(crate) confirm_defaults: bool,
    pub(crate) status: Option<String>,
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
        let search = ui.add(
            egui::TextEdit::singleline(&mut self.settings_page.query)
                .id(egui::Id::unique("settings-search"))
                .hint_text(i18n::t("settings-search"))
                .desired_width(280.0),
        );
        let jump = !self.settings_page.query.trim().is_empty()
            && (search.has_focus() || search.lost_focus())
            && ui.input(|input| input.key_pressed(egui::Key::Enter));
        if self.settings_page.query.trim().is_empty() {
            let mut chosen = self.settings_page.category;
            ui.horizontal_wrapped(|ui| {
                for group in GROUPS {
                    if ui.selectable_label(chosen == Some(group), i18n::t(group)).clicked() {
                        chosen = (chosen != Some(group)).then_some(group);
                    }
                }
            });
            self.settings_page.category = chosen;
        }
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
        let category = if query.is_empty() { self.settings_page.category } else { None };
        let target = jump.then(|| first_hit(&query)).flatten();
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.set_max_width(620.0);
            let hit = |label: &str| query.is_empty() || label.to_lowercase().contains(&query);
            for group in GROUPS {
                if category.is_some_and(|chosen| chosen != group) {
                    continue;
                }
                let pinned = category == Some(group);
                let mut titled = false;
                for field in fields::ALL.iter().filter(|field| group_of(field.id) == group) {
                    let label = i18n::t(field.label_key());
                    if !pinned && !hit(field.key) && !hit(&label) {
                        continue;
                    }
                    if !titled {
                        ui.add_space(8.0);
                        ui.strong(i18n::t(group));
                        titled = true;
                    }
                    let focus = target == Some(Hit::Field(field.id));
                    declared_row(self, ui, ctx, field, &hit, &mut theme_changed, focus);
                }
                if group == "settings-group-keys"
                    && (pinned || hit("key") || hit(i18n::t("view-keymode").as_str()))
                {
                    if !titled {
                        ui.add_space(8.0);
                        ui.strong(i18n::t(group));
                    }
                    keymode_row(self, ui, target == Some(Hit::KeyMode));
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
            self.settings_page.status = Some(if self.reload_settings() {
                i18n::t("settings-reloaded")
            } else {
                i18n::t("settings-reload-failed")
            });
        }
        if close {
            self.settings_page.open = false;
            self.focus_editor = true;
        }
    }

    fn apply_field_change(
        &mut self, id: FieldId, ctx: &egui::Context, ui: &mut egui::Ui, theme_changed: &mut bool,
    ) {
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
                ui.small(i18n::t("settings-restart-note"));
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

/// One row from the declaration table: value, write, side effects, and the per-field reset.
fn declared_row(
    app: &mut App, ui: &mut egui::Ui, ctx: &egui::Context, field: &Field,
    hit: &dyn Fn(&str) -> bool, theme_changed: &mut bool, focus: bool,
) {
    let label = i18n::t(field.label_key());
    if !hit(field.key) && !hit(&label) {
        return;
    }
    let mut value = fields::read(field, &app.settings);
    let mut changed = field_control(ui, field, &label, &mut value, focus);
    let default = fields::read(field, &Settings::default_for(i18n::current()));
    if changed {
        changed = fields::write(field, &mut app.settings, value);
    }
    if changed {
        app.apply_field_change(field.id, ctx, ui, theme_changed);
    }
    if fields::read(field, &app.settings) != default
        && ui.small_button(i18n::t("settings-reset-one")).clicked()
        && fields::write(field, &mut app.settings, default)
    {
        app.apply_field_change(field.id, ctx, ui, theme_changed);
    }
}

fn keymode_row(app: &mut App, ui: &mut egui::Ui, focus: bool) {
    ui.label(i18n::t("view-keymode"));
    let mut mode = app.settings.key_mode;
    let response = egui::ComboBox::from_id_salt("settings-keymode")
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
        })
        .response;
    if focus {
        response.request_focus();
    }
    if mode != app.settings.key_mode {
        app.settings.key_mode = mode;
        app.typography_changed = true;
    }
}

fn theme_label(code: &str) -> String {
    match code {
        "light" => i18n::t("view-theme-light"),
        "dark" => i18n::t("view-theme-dark"),
        _ => i18n::t("view-theme-system"),
    }
}

/// Draw one declared field at its current value and report whether the reader changed it.
fn field_control(
    ui: &mut egui::Ui, field: &Field, label: &str, value: &mut Value, focus: bool,
) -> bool {
    match (&field.kind, value) {
        (FieldKind::Switch, Value::Bool(on)) => {
            let response = ui.checkbox(on, label);
            if focus {
                response.request_focus();
            }
            response.changed()
        }
        (FieldKind::Number { min, max, step }, Value::Number(number)) => {
            ui.label(label);
            let response = ui.add(egui::Slider::new(number, *min..=*max).step_by(*step));
            if focus {
                response.request_focus();
            }
            response.changed()
        }
        (FieldKind::Choice(set), Value::Text(choice)) => {
            ui.label(label);
            let before = choice.clone();
            let selected = choice_label(field, choice);
            let response = egui::ComboBox::from_id_salt(("settings-field", field.key))
                .selected_text(selected)
                .show_ui(ui, |ui| {
                    for option in fields::options(*set) {
                        let text = choice_label(field, &option);
                        if ui.selectable_label(*choice == option, text).clicked() {
                            *choice = option;
                        }
                    }
                })
                .response;
            if focus {
                response.request_focus();
            }
            *choice != before
        }
        (FieldKind::Text, Value::Text(text)) => {
            ui.label(label);
            let response = ui.add(egui::TextEdit::singleline(text).desired_width(280.0));
            if focus {
                response.request_focus();
            }
            response.changed()
        }
        _ => false,
    }
}

fn choice_label(field: &Field, code: &str) -> String {
    match (field.id, code) {
        (FieldId::Theme, code) => theme_label(code),
        (FieldId::Lang, "auto") => i18n::t("view-language-auto"),
        (FieldId::Lang, code) => i18n::Locale::from_code(code)
            .map(|locale| locale.name().to_owned())
            .unwrap_or_else(|| code.to_owned()),
        _ => code.to_owned(),
    }
}

#[cfg(test)]
#[path = "settings_page_tests.rs"]
mod tests;
