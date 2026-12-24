//! The caption row and the tab strip.

use crate::i18n;
use crate::*;

impl App {
    /// Row 1: caption. Tabs live here (like Notepad), window buttons on the
    /// right; dragging the empty part moves the window.
    pub(crate) fn caption(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let rect = ui.max_rect();
        ui.painter().rect_filled(rect, 0.0, theme::band());

        // Product mark on the left: the bundled S. icon, drawn from the same asset as the exe.
        let logo = egui::Rect::from_center_size(
            egui::pos2(rect.left() + 18.0, rect.center().y),
            egui::vec2(24.0, 24.0),
        );
        egui::Image::new(egui::include_image!("../../../assets/icon-256.png"))
            .fit_to_exact_size(logo.size())
            .paint_at(ui, logo);

        let drag =
            ui.interact(rect, egui::Id::unique("caption-drag"), egui::Sense::click_and_drag());
        if drag.drag_started() {
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        if drag.double_clicked() {
            let maximized = ctx.input(|input| input.viewport().maximized.unwrap_or(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
        }

        let x = super::caption_buttons::show(ui, ctx, rect);

        let strip = egui::Rect::from_min_max(
            egui::pos2(rect.left() + 32.0, rect.top()),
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
        let mut close = None;
        let mut plus_clicked = false;
        // Taken out of `self` for the duration of the strip: the text field edits the buffer
        // directly, and the tab responses still need `self` for menus and callbacks.
        let mut editing = self.renaming.take();
        let mut renamed = None;

        // Tabs scroll horizontally when they overflow; the "+" is part of that
        // same flow, so it always sits right after the last tab.
        let full = ui.max_rect();
        let mut strip = egui::Ui::new(
            ui.ctx().clone(),
            egui::Id::unique("tab-strip"),
            egui::UiBuilder::new().max_rect(full),
        );
        strip.set_clip_rect(full);
        // A horizontal strip under a mouse wheel: egui only gives the wheel to a horizontal area
        // with Shift held, so on an ordinary wheel the tabs past the edge were unreachable.
        if strip.rect_contains_pointer(full) {
            let wheel = ui.input(|input| input.smooth_scroll_delta);
            let across = wheel.x + wheel.y;
            if across != 0.0 {
                strip.scroll_with_delta(egui::vec2(-across, 0.0));
            }
        }
        egui::ScrollArea::horizontal().id_salt("tab-scroll").auto_shrink([false, false]).show(
            &mut strip,
            |ui| {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    for index in 0..self.tabs.len() {
                        let path = self.path_of(index);
                        let has_file = self.has_file_path(index);
                        let editing_here = editing.as_ref().is_some_and(|(i, _)| *i == index);
                        // An image names itself with an empty string, so the tab used to draw a
                        // colour bar and nothing else. The file name is what the reader wants.
                        let mut title = self.tabs[index].name().to_owned();
                        if title.is_empty() {
                            title =
                                path.rsplit(['/', '\\']).next().unwrap_or(path.as_str()).to_owned();
                        }
                        // An unsaved tab carries a sentinel in the model; the word on screen
                        // comes from the catalogue so it follows the interface language.
                        if self.tabs[index].is_untitled() {
                            title = i18n::t("tab-untitled");
                        }
                        let active = index == self.active;
                        let dirty = self.state.get(index).is_some_and(|state| state.edit.dirty);
                        let extension = path
                            .rsplit_once('.')
                            .map(|(_, extension)| extension.to_ascii_lowercase());
                        // Measured, not guessed from the character count: 7.6 points per
                        // character is a Latin average, so a name with CJK in it ran under the
                        // close button and the type badge.
                        let measured = if editing_here {
                            editing.as_ref().map_or(title.as_str(), |(_, name)| {
                                if name.is_empty() { " " } else { name.as_str() }
                            })
                        } else {
                            title.as_str()
                        };
                        let title_w = ui.ctx().fonts_mut(|fonts| {
                            fonts
                                .layout_no_wrap(
                                    measured.to_owned(),
                                    egui::FontId::proportional(12.5),
                                    egui::Color32::WHITE,
                                )
                                .size()
                                .x
                        });
                        let width = (title_w + 82.0).clamp(96.0, 260.0);
                        let (rect, response) =
                            ui.allocate_exact_size(egui::vec2(width, 26.0), egui::Sense::click());

                        if active || editing_here {
                            theme::paint_chip(
                                ui.painter(),
                                rect,
                                theme::surface(theme::Surface::High),
                            );
                            ui.painter().rect_stroke(
                                rect,
                                theme::radius_sm(),
                                egui::Stroke::new(
                                    1.0,
                                    if editing_here { theme::accent() } else { theme::border() },
                                ),
                                egui::StrokeKind::Inside,
                            );
                        } else if response.hovered() {
                            theme::paint_chip(ui.painter(), rect, theme::hover());
                        }

                        if !editing_here && response.double_clicked() {
                            self.begin_rename(index);
                        }
                        if !editing_here {
                            response.context_menu(|ui| {
                                if has_file && ui.button(i18n::t("tab-copy-path")).clicked() {
                                    self.copy_file_path(ui.ctx(), index);
                                    ui.close();
                                }
                                if ui.button(i18n::t("tab-rename")).clicked() {
                                    self.begin_rename(index);
                                    ui.close();
                                }
                                if ui.button(i18n::t("tab-close")).clicked() {
                                    close = Some(index);
                                    ui.close();
                                }
                            });
                        }

                        // The type bar stays visible while the title itself becomes a real field.
                        {
                            // The type bar, then the title, then the extension: a
                            // glance tells code from prose without reading the name.
                            let kind = extension.as_deref().map_or_else(theme::text3, |suffix| {
                                theme::tab_colour(type_colour(suffix))
                            });
                            ui.painter().rect_filled(
                                egui::Rect::from_min_size(
                                    rect.left_center() + egui::vec2(8.0, -6.0),
                                    egui::vec2(2.5, 12.0),
                                ),
                                1.0,
                                kind,
                            );
                            if !editing_here {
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
                        }
                        if editing_here && let Some((_, name)) = editing.as_mut() {
                            let edit_area = egui::Rect::from_min_max(
                                rect.left_top() + egui::vec2(16.0, 3.0),
                                rect.right_bottom() - egui::vec2(27.0, 3.0),
                            );
                            let outcome = super::rename_card::rename_field(
                                ui,
                                index,
                                edit_area,
                                name,
                                &mut self.rename_fresh,
                            );
                            if outcome != super::rename_card::RenameOutcome::Continue {
                                renamed = Some((index, outcome));
                            }
                        }
                        if dirty && !editing_here {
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
                            egui::FontId::proportional(11.5),
                            if close_response.hovered() { theme::card() } else { theme::text3() },
                        );
                        close_response.clone().on_hover_text(i18n::t("menu-close-tab"));
                        if !path.is_empty() && !editing_here {
                            response.clone().on_hover_ui(|ui| {
                                ui.label(egui::RichText::new(&path).size(11.5).monospace());
                                if has_file {
                                    ui.label(
                                        egui::RichText::new(i18n::t("tab-path-hint"))
                                            .size(11.0)
                                            .color(theme::text3()),
                                    );
                                }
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
                        ui.allocate_exact_size(egui::vec2(26.0, 26.0), egui::Sense::click());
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

        if let Some((index, outcome)) = renamed {
            let name = editing.as_ref().map(|(_, name)| name.clone()).unwrap_or_default();
            self.rename_fresh = false;
            match outcome {
                super::rename_card::RenameOutcome::Cancel => editing = None,
                super::rename_card::RenameOutcome::Commit if name.trim().is_empty() => {
                    // An empty name cannot replace the file; keep the field alive and selected.
                    self.rename_fresh = true;
                }
                super::rename_card::RenameOutcome::Commit => {
                    let target = self.rename_target(name.trim());
                    self.apply_rename(index, target);
                    editing = None;
                }
                super::rename_card::RenameOutcome::Continue => {}
            }
        }
        if self.renaming.is_none() && editing.is_some() {
            self.renaming = editing;
        }
        if plus_clicked {
            self.new_untitled();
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

#[cfg(test)]
#[path = "settings_tab_tests.rs"]
mod settings_tab_tests;
