//! The caption row and the tab strip.

use crate::*;

impl App {
    /// Row 1: caption. Tabs live here (like Notepad), window buttons on the
    /// right; dragging the empty part moves the window.
    pub(crate) fn caption(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let rect = ui.max_rect();
        ui.painter().rect_filled(rect, 0.0, theme::chrome());

        // Product mark on the left: a placeholder badge until a real icon lands.
        let logo = egui::Rect::from_center_size(
            egui::pos2(rect.left() + 22.0, rect.center().y),
            egui::vec2(24.0, 24.0),
        );
        theme::paint_chip(ui.painter(), logo, theme::accent());
        ui.painter().text(
            logo.center(),
            egui::Align2::CENTER_CENTER,
            "J",
            egui::FontId::proportional(13.0),
            theme::card(),
        );

        let drag =
            ui.interact(rect, egui::Id::unique("caption-drag"), egui::Sense::click_and_drag());
        if drag.drag_started() {
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        if drag.double_clicked() {
            let maximized = ctx.input(|input| input.viewport().maximized.unwrap_or(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
        }

        let mut x = rect.right();
        for (icon, command, close) in [
            ("×", egui::ViewportCommand::Close, true),
            ("□", egui::ViewportCommand::Maximized(true), false),
            ("—", egui::ViewportCommand::Minimized(true), false),
        ] {
            let button = egui::Rect::from_min_max(
                egui::pos2(x - theme::WINDOW_BTN_W, rect.top()),
                egui::pos2(x, rect.bottom()),
            );
            x -= theme::WINDOW_BTN_W;
            let response =
                ui.interact(button, egui::Id::unique(("winbtn", icon)), egui::Sense::click());
            if response.hovered() {
                let fill = if close { theme::close_hover() } else { theme::hover() };
                ui.painter().rect_filled(button, 0.0, fill);
            }
            ui.painter().text(
                button.center(),
                egui::Align2::CENTER_CENTER,
                icon,
                egui::FontId::proportional(13.0),
                if response.hovered() && close { theme::card() } else { theme::text2() },
            );
            if response.clicked() {
                ctx.send_viewport_cmd(command);
            }
        }

        let strip = egui::Rect::from_min_max(
            egui::pos2(rect.left() + 44.0, rect.top()),
            egui::pos2(x - 6.0, rect.bottom()),
        );
        let mut strip_ui = egui::Ui::new(
            ctx.clone(),
            egui::Id::unique("tab-strip"),
            egui::UiBuilder::new()
                .max_rect(strip)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        strip_ui.set_clip_rect(strip);
        self.tabs_ui(&mut strip_ui);
        ui.painter().hline(rect.x_range(), rect.bottom(), egui::Stroke::new(1.0, theme::border()));
    }

    pub(crate) fn tabs_ui(&mut self, ui: &mut egui::Ui) {
        let mut switch_to = None;
        let mut rename_done: Option<(usize, String)> = None;
        let mut close = None;
        let mut plus_clicked = false;

        // Tabs scroll horizontally when they overflow; the "+" is part of that
        // same flow, so it always sits right after the last tab.
        let full = ui.max_rect();
        let mut strip = egui::Ui::new(
            ui.ctx().clone(),
            egui::Id::unique("tab-strip"),
            egui::UiBuilder::new().max_rect(full),
        );
        strip.set_clip_rect(full);
        egui::ScrollArea::horizontal().id_salt("tab-scroll").auto_shrink([false, false]).show(
            &mut strip,
            |ui| {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    for index in 0..self.tabs.len() {
                        let title = self.tabs[index].name().to_owned();
                        let path = self.path_of(index);
                        let active = index == self.active;
                        let dirty = self.state.get(index).is_some_and(|state| state.edit.dirty);
                        let extension = path
                            .rsplit_once('.')
                            .map(|(_, extension)| extension.to_ascii_lowercase());
                        let width = (title.chars().count() as f32 * 7.6 + 82.0).clamp(120.0, 240.0);
                        let (rect, response) =
                            ui.allocate_exact_size(egui::vec2(width, 28.0), egui::Sense::click());

                        if active {
                            theme::paint_chip(
                                ui.painter(),
                                rect,
                                theme::surface(theme::Surface::High),
                            );
                            ui.painter().rect_stroke(
                                rect,
                                theme::radius_sm(),
                                egui::Stroke::new(1.0, theme::border()),
                                egui::StrokeKind::Inside,
                            );
                        } else if response.hovered() {
                            theme::paint_chip(ui.painter(), rect, theme::hover());
                        }

                        if response.double_clicked() {
                            self.renaming = Some((index, title.clone()));
                            self.rename_focused = false;
                        }
                        response.context_menu(|ui| {
                            if ui.button("重命名").clicked() {
                                self.renaming = Some((index, title.clone()));
                                self.rename_focused = false;
                                ui.close();
                            }
                            if ui.button("关闭").clicked() {
                                close = Some(index);
                                ui.close();
                            }
                        });

                        let renaming =
                            self.renaming.as_ref().is_some_and(|(target, _)| *target == index);
                        if renaming {
                            if let Some((_, buffer)) = self.renaming.as_mut() {
                                let edit_rect = egui::Rect::from_min_max(
                                    rect.left_top() + egui::vec2(8.0, 3.0),
                                    rect.right_bottom() - egui::vec2(34.0, 3.0),
                                );
                                let edit = ui.put(
                                    edit_rect,
                                    egui::TextEdit::singleline(buffer)
                                        .font(egui::FontId::proportional(12.5))
                                        .frame(egui::Frame::NONE)
                                        .margin(egui::Margin::symmetric(2, 2)),
                                );
                                if !self.rename_focused {
                                    edit.request_focus();
                                    self.rename_focused = true;
                                }
                                let enter = ui.input(|input| input.key_pressed(egui::Key::Enter));
                                let escape = ui.input(|input| input.key_pressed(egui::Key::Escape));
                                if enter {
                                    rename_done = Some((index, buffer.clone()));
                                } else if escape {
                                    rename_done = Some((index, String::new()));
                                } else if edit.lost_focus() {
                                    rename_done = Some((index, buffer.clone()));
                                }
                            }
                        } else {
                            // The type bar, then the title, then the extension: a
                            // glance tells code from prose without reading the name.
                            let kind = extension.as_deref().map_or_else(theme::text3, type_colour);
                            ui.painter().rect_filled(
                                egui::Rect::from_min_size(
                                    rect.left_center() + egui::vec2(8.0, -6.0),
                                    egui::vec2(2.5, 12.0),
                                ),
                                1.0,
                                kind,
                            );
                            ui.painter().text(
                                rect.left_center() + egui::vec2(18.0, 0.0),
                                egui::Align2::LEFT_CENTER,
                                &title,
                                egui::FontId::proportional(12.5),
                                if active { theme::text() } else { theme::text2() },
                            );
                            if let Some(extension) = &extension {
                                ui.painter().text(
                                    rect.right_center() - egui::vec2(30.0, 0.0),
                                    egui::Align2::RIGHT_CENTER,
                                    extension,
                                    egui::FontId::proportional(9.5),
                                    theme::text3(),
                                );
                            }
                        }
                        if dirty {
                            ui.painter().circle_filled(
                                rect.left_center() + egui::vec2(width - 32.0, 0.0),
                                2.5,
                                if active { theme::accent() } else { theme::text3() },
                            );
                        }

                        let close_rect = egui::Rect::from_center_size(
                            rect.right_center() - egui::vec2(14.0, 0.0),
                            egui::vec2(18.0, 18.0),
                        );
                        let close_response = ui.interact(
                            close_rect,
                            egui::Id::unique(("tab-close", index)),
                            egui::Sense::click(),
                        );
                        if close_response.hovered() {
                            ui.painter().rect_filled(
                                close_rect,
                                theme::radius_sm(),
                                theme::close_hover(),
                            );
                        }
                        ui.painter().text(
                            close_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "×",
                            egui::FontId::proportional(13.0),
                            if close_response.hovered() { theme::card() } else { theme::text3() },
                        );
                        if !path.is_empty() {
                            response.clone().on_hover_ui(|ui| {
                                ui.label(egui::RichText::new(&path).size(11.5).monospace());
                            });
                        }
                        if close_response.clicked() {
                            close = Some(index);
                        } else if response.clicked() {
                            switch_to = Some(index);
                        }
                    }

                    // "+" hugs the last tab: same layout, no absolute placement.
                    ui.add_space(2.0);
                    let (plus, plus_response) =
                        ui.allocate_exact_size(egui::vec2(26.0, 28.0), egui::Sense::click());
                    if plus_response.hovered() {
                        theme::paint_chip(ui.painter(), plus, theme::hover());
                    }
                    ui.painter().text(
                        plus.center(),
                        egui::Align2::CENTER_CENTER,
                        "+",
                        egui::FontId::proportional(16.0),
                        if plus_response.hovered() { theme::text() } else { theme::text2() },
                    );
                    if plus_response.clicked() {
                        plus_clicked = true;
                    }
                });
            },
        );

        if plus_clicked {
            self.new_untitled();
        }
        if let Some((index, name)) = rename_done {
            self.renaming = None;
            if !name.trim().is_empty() {
                self.apply_rename(index, name);
            }
        }
        if let Some(index) = switch_to {
            self.activate(index);
        }
        if let Some(index) = close {
            self.request_close(index);
        }
    }

    pub(crate) fn path_of(&self, index: usize) -> String {
        self.tabs
            .get(index)
            .and_then(|doc| match doc.source() {
                Source::Direct(path) => Some(path.display().to_string()),
                _ => None,
            })
            .unwrap_or_default()
    }
}
