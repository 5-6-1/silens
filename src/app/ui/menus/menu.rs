//! The menu bar, its rows, and the configuration menu.

// The 视图 menu lives beside this file rather than in a `menu/` folder, so the module path
// stays one directory deep and needs no line in `app/mod.rs`.
#[path = "menu_view.rs"]
mod view;

use super::icons::Glyph;
use super::menu_badge::badge_button;
use crate::*;

impl App {
    pub(crate) fn menu_bar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let mut action = None;
        self.recent_menu = self.places.recent(10);
        let rect = ui.max_rect();
        ui.painter().rect_filled(rect, 0.0, theme::band());

        ui.horizontal_centered(|ui| {
            ui.add_space(8.0);
            let sidebar_active = self.sidebar.is_some() && self.sidebar_open;
            if ui
                .selectable_label(sidebar_active, i18n::t("menu-outline"))
                .on_hover_text(i18n::tf(
                    "menu-sidebar_hint",
                    &[("shortcut", i18n::Val::Text("Ctrl+B"))],
                ))
                .clicked()
            {
                if self.sidebar.is_some() {
                    self.sidebar_open = !self.sidebar_open;
                    self.persist();
                } else {
                    action = Some(Action::OpenFolder);
                }
            }
            ui.menu_button(i18n::t("menu-file"), |ui| {
                if Self::menu_row_icon(ui, Some(Glyph::New), &i18n::t("menu-file-new"), "Ctrl+N") {
                    action = Some(Action::NewFile);
                    ui.close();
                }
                if Self::menu_row_icon(
                    ui,
                    Some(Glyph::Rename),
                    &i18n::t("menu-file-rename"),
                    "Ctrl+R",
                ) {
                    action = Some(Action::Rename);
                    ui.close();
                }
                self.copy_path_row(ui, &mut action);
                if Self::menu_row_icon(ui, Some(Glyph::Open), &i18n::t("menu-file-open"), "Ctrl+O")
                {
                    action = Some(Action::OpenFile);
                    ui.close();
                }
                if Self::menu_row_icon(
                    ui,
                    Some(Glyph::OpenFolder),
                    &i18n::t("menu-file-open_folder"),
                    "",
                ) {
                    action = Some(Action::OpenFolder);
                    ui.close();
                }
                if Self::menu_row_icon(
                    ui,
                    Some(Glyph::Settings),
                    &i18n::t("menu-file-open_settings"),
                    "",
                ) {
                    action = Some(Action::OpenSettings);
                    ui.close();
                }
                if Self::menu_row_icon(
                    ui,
                    Some(Glyph::Save),
                    &i18n::t("menu-file-reload_settings"),
                    "",
                ) {
                    action = Some(Action::ReloadSettings);
                    ui.close();
                }
                if Self::menu_row_icon(
                    ui,
                    Some(Glyph::Undo),
                    &i18n::t("menu-file-restore_defaults"),
                    "",
                ) {
                    action = Some(Action::RestoreDefaultSettings);
                    ui.close();
                }
                Self::menu_submenu(
                    ui,
                    Some(Glyph::Recent),
                    &i18n::t("menu-file-recent"),
                    "",
                    |ui| {
                        if let Some(pick) = super::menu_recent::recent(ui, &self.recent_menu) {
                            action = Some(pick);
                        }
                    },
                );
                ui.separator();
                if Self::menu_row_icon(ui, Some(Glyph::Save), &i18n::t("menu-file-save"), "Ctrl+S")
                {
                    action = Some(Action::Save);
                    ui.close();
                }
                if Self::menu_row_icon(ui, Some(Glyph::SaveAs), &i18n::t("menu-file-save_as"), "") {
                    action = Some(Action::SaveAs);
                    ui.close();
                }
                ui.separator();
                if Self::menu_row_icon(
                    ui,
                    Some(Glyph::Close),
                    &i18n::t("menu-file-close_tab"),
                    "Ctrl+W",
                ) {
                    action = Some(Action::CloseTab);
                    ui.close();
                }
                if Self::menu_row_icon(ui, Some(Glyph::Quit), &i18n::t("menu-file-quit"), "") {
                    action = Some(Action::Quit);
                    ui.close();
                }
            });
            ui.menu_button(i18n::t("menu-edit"), |ui| {
                if Self::menu_row_icon(ui, Some(Glyph::Undo), &i18n::t("menu-edit-undo"), "Ctrl+Z")
                {
                    action = Some(Action::Undo);
                    ui.close();
                }
                if Self::menu_row_icon(
                    ui,
                    Some(Glyph::Redo),
                    &i18n::t("menu-edit-redo"),
                    "Ctrl+Shift+Z",
                ) {
                    action = Some(Action::Redo);
                    ui.close();
                }
                if Self::menu_row_icon(
                    ui,
                    Some(Glyph::SelectAll),
                    &i18n::t("menu-edit-select_all"),
                    "Ctrl+A",
                ) {
                    action = Some(Action::SelectAll);
                    ui.close();
                }
                ui.separator();
                if Self::menu_row_icon(ui, Some(Glyph::Find), &i18n::t("menu-edit-find"), "Ctrl+F")
                {
                    action = Some(Action::Find);
                    ui.close();
                }
                if Self::menu_row_icon(
                    ui,
                    Some(Glyph::Goto),
                    &i18n::t("menu-edit-goto"),
                    "Ctrl+G / F4",
                ) {
                    action = Some(Action::Goto);
                    ui.close();
                }
            });
            // 视图 remains one custom popup so its row styling and width stay measured here;
            // every row that acts closes the popup by hand.
            egui::containers::menu::MenuButton::new(i18n::t("menu-view"))
                .config(
                    egui::containers::menu::MenuConfig::new()
                        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside),
                )
                .ui(ui, |ui| self.view_menu(ui, &mut action));
            self.middle_strip(ui, &mut action);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(2.0);
                let gear = ui.allocate_response(egui::vec2(24.0, 24.0), egui::Sense::click());
                if gear.hovered() {
                    ui.painter().rect_filled(gear.rect, theme::radius_sm(), theme::hover());
                }
                super::icons::paint(ui.painter(), gear.rect, Glyph::Settings, theme::text2());
                if gear.on_hover_text(i18n::t("settings-title")).clicked() {
                    action = Some(Action::OpenSettings);
                }
                ui.add_space(1.0);
                // No render/edit switch: picking a configuration *is* picking the side.
                self.config_menu(ui);
                self.readonly_notice(ui);
            });
        });

        ui.painter().hline(rect.x_range(), rect.bottom(), egui::Stroke::new(1.0, theme::border()));
        if let Some(action) = action {
            self.apply(action, ctx);
        }
    }

    /// Configuration picker: only configurations that admit this file, plus the
    /// parameters of the active one.
    pub(crate) fn config_menu(&mut self, ui: &mut egui::Ui) {
        let current = self.resolved_config();
        let suffix = self.active_suffix();
        // Both aspects are listed: choosing a row also chooses the side.

        let admitted: Vec<usize> = (0..CONFIGURES.len())
            .filter(|index| {
                self.mappings.admits(*index, suffix.as_deref()) || CONFIGURES[*index].any_suffix()
            })
            .collect();

        let name = crate::configure::display_name(configure(current).name());

        let mut pick: Option<usize> = None;
        let button = ui.add(badge_button(&name, configure(current).aspect(), true, false));
        if button.clicked() {
            self.show_config = !self.show_config;
        }
        // Not `Popup::menu`: a menu closes on the click that focuses a field inside it, so the
        // `语法` box could be seen but never typed into. This popup belongs to the app, and the
        // badge, Escape, or choosing a row is what closes it.
        let open = std::mem::take(&mut self.show_config);
        let popup = egui::Popup::from_response(&button).open(open).gap(4.0).show(|ui| {
            ui.set_max_width(Self::MENU_W);
            for index in &admitted {
                // The aspect is a badge, so a row says which side it switches to without
                // spelling it out in the name.
                // The tick is on the configuration this tab is actually on. It used to be
                // withheld while the suffix was deciding, so that the state could be read off a
                // 跟随文件类型 row — but that row said the same thing in words and could not be
                // understood at a glance, and a picker with nothing ticked reads as broken.
                let chosen = *index == current;
                let row = ui.horizontal(|ui| {
                    ui.add(badge_button(
                        &crate::configure::display_name(configure(*index).name()),
                        configure(*index).aspect(),
                        false,
                        chosen,
                    ))
                });
                if row.inner.clicked() {
                    pick = Some(*index);
                }
            }
            let parameters: Vec<_> = configure(current)
                .parameters()
                .into_iter()
                .filter(|parameter| !crate::configure::typography_keys().contains(&parameter.key))
                .collect();
            let syntax = configure(current).syntax_field();
            if !parameters.is_empty() || syntax {
                ui.separator();
                if syntax {
                    let suffix = self.active_suffix();
                    self.syntax_row(ui, suffix.as_deref());
                }
                if !parameters.is_empty() {
                    // Every row looks the same: label, a − value + stepper, nothing else. A slider
                    // at this width drew as a bare slot with the number parked far away.
                    //
                    // A switch on/off parameter is a tick row, the same one the 视图 menu uses.
                    // It used to be an `egui::Checkbox`, which this theme made invisible: egui
                    // paints the box with `widgets.inactive.bg_fill` and `bg_stroke`, and both
                    // are transparent here, so an unticked box drew nothing at all and could not
                    // be found, let alone clicked.
                    let (flags, knobs): (Vec<_>, Vec<_>) = parameters
                        .into_iter()
                        .partition(|parameter| (parameter.max - parameter.min) <= 1.0);
                    for parameter in flags {
                        let on =
                            self.active_value(parameter.key).unwrap_or(parameter.default) >= 0.5;
                        // A large file is guarded read-only until its whole text arrives: say so
                        // in the row, with the load's progress, instead of a plain tick.
                        let guarded = parameter.key == configure::READONLY_PARAMETER.key
                            && self.state.get(self.active).is_some_and(|state| {
                                state.file.forced_read_only == ForcedReadOnly::Large
                            });
                        let label = if guarded {
                            let forced = i18n::t("readonly-forced");
                            match self.active_load() {
                                Some((fraction, _)) => {
                                    format!("{forced} · {:.0}%", f64::from(fraction) * 100.0)
                                }
                                None => forced,
                            }
                        } else {
                            i18n::t(parameter.label)
                        };
                        if Self::menu_row_icon(ui, on.then_some(Glyph::Check), &label, "") {
                            let value = if on { 0.0 } else { 1.0 };
                            self.set_parameter(parameter.key, value);
                            self.persist();
                            self.refresh_instance();
                        }
                    }
                    if knobs.is_empty() {
                        return;
                    }
                    egui::Grid::new("config-parameters").num_columns(2).spacing([12.0, 6.0]).show(
                        ui,
                        |ui| {
                            for parameter in knobs {
                                let mut value =
                                    self.active_value(parameter.key).unwrap_or(parameter.default);
                                ui.label(egui::RichText::new(i18n::t(parameter.label)).size(12.0));
                                let changed =
                                    Self::stepper(ui, &mut value, parameter.min, parameter.max);
                                ui.end_row();
                                if changed {
                                    self.set_parameter(parameter.key, value);
                                    self.persist();
                                    self.refresh_instance();
                                }
                            }
                        },
                    );
                }
            }
        });
        // Open while in use; Escape, a click outside, or a pick closes it.
        self.show_config = if let Some(inner) = &popup {
            let inside = inner.response.rect.union(button.rect).contains(
                ui.input(|input| input.pointer.interact_pos()).unwrap_or(egui::Pos2::ZERO),
            );
            let escaped = ui.input(|input| input.key_pressed(egui::Key::Escape));
            let clicked_out = ui.input(|input| input.pointer.any_click()) && !inside;
            pick.is_none() && !escaped && !clicked_out
        } else {
            false
        };

        if let Some(index) = pick {
            // A render configuration puts the tab on the render side and an edit one on the
            // edit side: the choice *is* the side. `switch_config` sets the side as well, so the
            // picker does not repeat it.
            self.chose_config(index);
            // Remember the choice for this suffix, so the next file of the same kind opens the
            // same way. There is no way back to "let the suffix decide" any more: the resolver
            // is what the tab already followed before the first pick, and a row that undid a
            // choice is a row most readers never need.
            if let Some(suffix) = self.active_suffix() {
                self.settings.config_for.insert(suffix, CONFIGURES[index].name().to_owned());
                self.settings.save();
            }
        }
    }
}
