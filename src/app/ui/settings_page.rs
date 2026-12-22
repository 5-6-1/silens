//! The settings page: the one place that edits the window's own preferences.
//!
//! It is deliberately thin: every control goes through the same setter the menus use and
//! saves the same `settings.conf`.  Nothing here is a second configuration store.

use super::settings_controls::{dropdown, dropdown_open, field_control};
use super::settings_search::{GROUPS, Hit, first_hit, group_of};
use crate::settings::settings::fields::{self, Field, FieldId};
use crate::settings::{KeyMode, Settings};
use crate::*;

#[path = "settings_escape.rs"]
mod settings_escape;
#[derive(Default)]
pub(crate) struct SettingsPage {
    pub(crate) open: bool,
    pub(crate) query: String,
    pub(crate) category: Option<&'static str>,
    pub(crate) confirm_defaults: bool,
    pub(crate) status: Option<String>,
    pub(crate) recording: Option<&'static str>,
    pub(crate) pending_shortcut: Option<super::settings_shortcuts::ShortcutPrompt>,
    pub(crate) outline: super::settings_outline::Outline,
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

    pub(crate) fn settings_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        super::settings_watch::poll(self, ctx);
        let recorded_key = super::settings_shortcuts::capture(self, ctx);
        let list_has_escape = dropdown_open(ctx);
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
        super::settings_diagnostics::show(ui, &self.settings_page.diagnostics);
        ui.separator();

        let query = self.settings_page.query.trim().to_lowercase();
        let category = if query.is_empty() { self.settings_page.category } else { None };
        let target = jump.then(|| first_hit(&query)).flatten();
        let show_outline = query.is_empty() && category.is_none();
        let pending = self.settings_page.outline.take_jump();
        let mut drawn = Vec::new();
        ui.horizontal_top(|ui| {
            if show_outline {
                let _ = self.settings_page.outline.column(ui);
            }
            let out = egui::ScrollArea::vertical()
                .id_salt("settings-scroll")
                .auto_shrink([false, false])
                .animated(false)
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_max_width(620.0);
                        let hit =
                            |label: &str| query.is_empty() || label.to_lowercase().contains(&query);
                        for group in GROUPS {
                            if category.is_some_and(|chosen| chosen != group) {
                                continue;
                            }
                            let pinned = category == Some(group);
                            let mut titled = false;
                            let mut noted = false;
                            for field in
                                fields::ALL.iter().filter(|field| group_of(field.id) == group)
                            {
                                let label = i18n::t(field.label_key());
                                if !pinned && !hit(field.key) && !hit(&label) {
                                    continue;
                                }
                                if !titled {
                                    super::settings_outline::heading(
                                        ui, group, pending, &mut drawn,
                                    );
                                    titled = true;
                                }
                                if !noted {
                                    group_note(ui, group);
                                    noted = true;
                                }
                                let focus = target == Some(Hit::Field(field.id));
                                declared_row(self, ui, ctx, field, &hit, &mut theme_changed, focus);
                            }
                            if group == "settings-group-keys"
                                && (pinned
                                    || hit("key")
                                    || hit(i18n::t("view-keymode").as_str())
                                    || super::settings_shortcuts::any_hit(self, &hit))
                            {
                                if !titled {
                                    super::settings_outline::heading(
                                        ui, group, pending, &mut drawn,
                                    );
                                }
                                if !noted {
                                    group_note(ui, group);
                                }
                                if pinned || hit("key") || hit(i18n::t("view-keymode").as_str()) {
                                    keymode_row(self, ui, target == Some(Hit::KeyMode));
                                }
                                super::settings_shortcuts::rows(self, ui, &hit);
                            }
                        }
                        if category.is_none() {
                            super::settings_config::rows(self, ui, &hit, target);
                        }
                    });
                });
            self.settings_page.outline.observe(
                &drawn,
                out.state.clamped_offset().y,
                out.inner_rect,
            );
            if show_outline {
                super::settings_outline::sticky(&self.settings_page.outline, ui, out.inner_rect);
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
            self.settings_page.recording = None;
            self.settings_page.pending_shortcut = None;
        }
        if reload {
            self.settings_page.recording = None;
            self.settings_page.pending_shortcut = None;
            self.settings_page.status = Some(if self.reload_settings() {
                i18n::t("settings-reloaded")
            } else {
                i18n::t("settings-reload-failed")
            });
        }
        if settings_escape::closes_page(self, ctx, recorded_key, list_has_escape) {
            close = true;
        }
        if close {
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

fn keymode_row(app: &mut App, ui: &mut egui::Ui, focus: bool) {
    let modes = [KeyMode::Normal, KeyMode::Helix];
    let labels: Vec<String> = modes.iter().map(|mode| keymode_label(*mode)).collect();
    let selected = modes.iter().position(|mode| *mode == app.settings.key_mode);
    let current = keymode_label(app.settings.key_mode);
    let owner = egui::Id::unique("settings-keymode");
    let mut chosen = None;
    ui.horizontal(|ui| {
        ui.label(i18n::t("view-keymode"));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            chosen = dropdown(ui, owner, &current, &labels, selected, focus);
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
fn group_note(ui: &mut egui::Ui, group: &str) {
    if let Some(note) = crate::settings::settings::notes::text(group) {
        super::settings_note::show(ui, &note);
    }
}

#[cfg(test)]
#[path = "settings_page_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "settings_actions_tests.rs"]
mod action_tests;
