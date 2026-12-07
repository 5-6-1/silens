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
                .selectable_label(sidebar_active, "目录")
                .on_hover_text("侧边栏（Ctrl+B）")
                .clicked()
            {
                if self.sidebar.is_some() {
                    self.sidebar_open = !self.sidebar_open;
                    self.persist();
                } else {
                    action = Some(Action::OpenFolder);
                }
            }
            ui.menu_button("文件", |ui| {
                ui.set_width(Self::MENU_W);
                if Self::menu_row_icon(ui, Some(Glyph::New), "新建", "Ctrl+N") {
                    action = Some(Action::NewFile);
                    ui.close();
                }
                if Self::menu_row_icon(ui, Some(Glyph::Rename), "重命名当前标签…", "Ctrl+R")
                {
                    action = Some(Action::Rename);
                    ui.close();
                }
                if Self::menu_row_icon(ui, Some(Glyph::Open), "打开文件…", "Ctrl+O") {
                    action = Some(Action::OpenFile);
                    ui.close();
                }
                if Self::menu_row_icon(ui, Some(Glyph::OpenFolder), "打开文件夹…", "") {
                    action = Some(Action::OpenFolder);
                    ui.close();
                }
                if Self::menu_row_icon(ui, Some(Glyph::SaveAs), "打开设置文件…", "") {
                    action = Some(Action::OpenSettings);
                    ui.close();
                }
                Self::menu_submenu(ui, Some(Glyph::Recent), "最近打开", |ui| {
                    if let Some(pick) = super::menu_recent::recent(ui, &self.recent_menu) {
                        action = Some(pick);
                    }
                });
                ui.separator();
                if Self::menu_row_icon(ui, Some(Glyph::Save), "保存", "Ctrl+S") {
                    action = Some(Action::Save);
                    ui.close();
                }
                if Self::menu_row_icon(ui, Some(Glyph::SaveAs), "另存为…", "") {
                    action = Some(Action::SaveAs);
                    ui.close();
                }
                ui.separator();
                if Self::menu_row_icon(ui, Some(Glyph::Close), "关闭标签", "Ctrl+W") {
                    action = Some(Action::CloseTab);
                    ui.close();
                }
                if Self::menu_row_icon(ui, Some(Glyph::Quit), "退出", "") {
                    action = Some(Action::Quit);
                    ui.close();
                }
            });
            ui.menu_button("编辑", |ui| {
                ui.set_width(Self::MENU_W);
                if Self::menu_row_icon(ui, Some(Glyph::Undo), "撤销", "Ctrl+Z") {
                    action = Some(Action::Undo);
                    ui.close();
                }
                if Self::menu_row_icon(ui, Some(Glyph::Redo), "重做", "Ctrl+Shift+Z") {
                    action = Some(Action::Redo);
                    ui.close();
                }
                if Self::menu_row_icon(ui, Some(Glyph::SelectAll), "全选", "Ctrl+A") {
                    action = Some(Action::SelectAll);
                    ui.close();
                }
                ui.separator();
                if Self::menu_row_icon(ui, Some(Glyph::Find), "查找 / 替换", "Ctrl+F") {
                    action = Some(Action::Find);
                    ui.close();
                }
                if Self::menu_row_icon(ui, Some(Glyph::Goto), "跳行", "Ctrl+G / F4") {
                    action = Some(Action::Goto);
                    ui.close();
                }
            });
            ui.menu_button("视图", |ui| self.view_menu(ui, &mut action));
            self.middle_strip(ui, &mut action);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(8.0);
                let help =
                    ui.add(egui::Button::new(egui::RichText::new("?").size(13.0)).frame(false));
                if help.on_hover_text("快捷键（F1）").clicked() {
                    action = Some(Action::Shortcuts);
                }
                ui.add_space(6.0);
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

        // A read-only configuration admits no suffix — it is chosen, not matched — so the suffix
        // filter would hide it, and there was no way back into read-only from the picker.
        let admitted: Vec<usize> = (0..CONFIGURES.len())
            .filter(|index| {
                CONFIGURES[*index].read_only()
                    || self.mappings.admits(*index, suffix.as_deref())
                    || CONFIGURES[*index].any_suffix()
            })
            .collect();

        let name = CONFIGURES[current].name();

        let mut pick: Option<usize> = None;
        // The door to the 排版 sheet closes the popup: leaving it open put the sheet behind a
        // menu that was still drawn on top of it.
        let mut opened_sheet = false;
        let button = ui.add(badge_button(name, CONFIGURES[current].aspect(), true, false));
        if button.clicked() {
            self.show_config = !self.show_config;
        }
        // Not `Popup::menu`: a menu closes on the click that focuses a field inside it, so the
        // `语法` box could be seen but never typed into. This popup belongs to the app, and the
        // badge, Escape, or choosing a row is what closes it.
        let open = std::mem::take(&mut self.show_config);
        let popup = egui::Popup::from_response(&button).open(open).gap(4.0).show(|ui| {
            ui.set_width(Self::MENU_W);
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
                        CONFIGURES[*index].name(),
                        CONFIGURES[*index].aspect(),
                        false,
                        chosen,
                    ))
                });
                if row.inner.clicked() {
                    pick = Some(*index);
                }
            }
            let parameters = CONFIGURES[current].parameters();
            if !parameters.is_empty() {
                ui.separator();
                // Whose values these are, said out loud: 排版… writes every file type, and
                // without the scope on both halves they read as the same screen twice.
                ui.label(
                    egui::RichText::new(format!("只作用于「{name}」"))
                        .size(11.0)
                        .color(theme::text3()),
                );
                if !CONFIGURES[current].read_only() && CONFIGURES[current].aspect().edits() {
                    let suffix = self.active_suffix();
                    self.syntax_row(ui, suffix.as_deref());
                }
                // Every row looks the same: label, a − value + stepper, nothing else. A slider at
                // this width drew as a bare slot with the number parked far away.
                egui::Grid::new("config-parameters").num_columns(2).spacing([12.0, 6.0]).show(
                    ui,
                    |ui| {
                        for parameter in parameters {
                            let mut value = self.config_values[current]
                                .get(parameter.key)
                                .copied()
                                .unwrap_or(parameter.default);
                            ui.label(egui::RichText::new(parameter.label).size(12.0));
                            let changed = if (parameter.max - parameter.min) <= 1.0 {
                                let mut on = value >= 0.5;
                                let clicked = ui.checkbox(&mut on, "").changed();
                                if clicked {
                                    value = if on { 1.0 } else { 0.0 };
                                }
                                clicked
                            } else {
                                Self::stepper(ui, &mut value, parameter.min, parameter.max)
                            };
                            ui.end_row();
                            if changed {
                                if let Some(values) = self.config_values.get_mut(current) {
                                    values.insert(parameter.key, value);
                                }
                                self.typography_changed = true;
                                self.persist();
                                self.render = None;
                            }
                        }
                    },
                );
                // One door to the one sheet, instead of a second copy of it in a popup that
                // closes on the first click: 排版… is the only place family, size, wrapping and
                // brightness are edited, and it writes every file type.
                ui.separator();
                if Self::menu_row(ui, "排版…（全部文件类型）", "") {
                    self.typography_backup = Some(self.config_values.clone());
                    self.show_typography = true;
                    opened_sheet = true;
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
            pick.is_none() && !opened_sheet && !escaped && !clicked_out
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
            self.render = None;
        }
    }
}
