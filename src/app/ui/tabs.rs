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

        // The window's own three buttons sit in a group of their own: a hairline separates them
        // from the tab strip, and their glyph is a size larger than a tab's `×`. A window close
        // and a tab close used to look alike in every respect while costing very different
        // mistakes — one file against every open file — so the pair is now told apart by place,
        // size and ink, not only by a hover tint.
        let group_left = rect.right() - theme::WINDOW_BTN_W * 3.0;
        ui.painter().vline(
            group_left,
            (rect.top() + 7.0)..=(rect.bottom() - 7.0),
            egui::Stroke::new(1.0, theme::border()),
        );
        let mut x = rect.right();
        // The middle button is a toggle: it used to send `Maximized(true)` whatever the window was
        // already doing, so on a maximized window it asked for the state the window was in and the
        // button did nothing. The glyph follows the state for the same reason — a maximized window
        // offering "maximize" is a lie the reader only notices by clicking it.
        let maximized = ctx.input(|input| input.viewport().maximized.unwrap_or(false));
        for (icon, close) in [("×", true), ("□", false), ("—", false)] {
            let button = egui::Rect::from_min_max(
                egui::pos2(x - theme::WINDOW_BTN_W, rect.top()),
                egui::pos2(x, rect.bottom()),
            );
            x -= theme::WINDOW_BTN_W;
            let response =
                ui.interact(button, egui::Id::unique(("winbtn", icon)), egui::Sense::click());
            if response.hovered() {
                let fill = if close { theme::close_hover() } else { theme::hover() };
                ui.painter().rect_filled(
                    button.shrink2(egui::vec2(2.0, 3.0)),
                    theme::radius_sm(),
                    fill,
                );
            }
            let ink = if response.hovered() && close {
                theme::card()
            } else if close {
                theme::text()
            } else {
                theme::text2()
            };
            if icon == "□" && maximized {
                // Restore, drawn as two overlapping squares rather than a glyph: the font may not
                // carry "❐", and a missing glyph here is a tofu box in the window's corner.
                let stroke = egui::Stroke::new(1.0, ink);
                let back = egui::Rect::from_min_size(
                    button.center() + egui::vec2(0.5, -4.5),
                    egui::vec2(8.0, 7.0),
                );
                let front = egui::Rect::from_min_size(
                    button.center() + egui::vec2(-4.5, -1.5),
                    egui::vec2(8.0, 6.0),
                );
                for rect in [back, front] {
                    ui.painter().rect_stroke(rect, 0.0, stroke, egui::StrokeKind::Inside);
                }
            } else {
                ui.painter().text(
                    button.center(),
                    egui::Align2::CENTER_CENTER,
                    icon,
                    egui::FontId::proportional(15.0),
                    ink,
                );
            }
            let response = response.on_hover_text(match (close, icon) {
                (true, _) => i18n::t("win-close-app"),
                (false, "□") => i18n::t("win-maximize"),
                _ => i18n::t("win-minimize"),
            });
            if response.clicked() {
                let command = match (close, icon) {
                    (true, _) => egui::ViewportCommand::Close,
                    (false, "□") => egui::ViewportCommand::Maximized(!maximized),
                    _ => egui::ViewportCommand::Minimized(true),
                };
                ctx.send_viewport_cmd(command);
            }
        }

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
        let (mut close_settings, mut plus_clicked) = (false, false);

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
                        // Settings in front takes the active chip away from every document.
                        let active = !self.settings_page.open && index == self.active;
                        let dirty = self.state.get(index).is_some_and(|state| state.edit.dirty);
                        let extension = path
                            .rsplit_once('.')
                            .map(|(_, extension)| extension.to_ascii_lowercase());
                        // Measured, not guessed from the character count: 7.6 points per
                        // character is a Latin average, so a name with CJK in it ran under the
                        // close button and the type badge.
                        let title_w = ui.ctx().fonts_mut(|fonts| {
                            fonts
                                .layout_no_wrap(
                                    title.clone(),
                                    egui::FontId::proportional(12.5),
                                    egui::Color32::WHITE,
                                )
                                .size()
                                .x
                        });
                        let width = (title_w + 82.0).clamp(96.0, 260.0);
                        let (rect, response) =
                            ui.allocate_exact_size(egui::vec2(width, 26.0), egui::Sense::click());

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
                            self.begin_rename(index);
                        }
                        response.context_menu(|ui| {
                            if ui.button(i18n::t("tab-rename")).clicked() {
                                self.begin_rename(index);
                                ui.close();
                            }
                            if ui.button(i18n::t("tab-close")).clicked() {
                                close = Some(index);
                                ui.close();
                            }
                        });

                        // Renaming happens on a card of its own (`rename_card`): the field that
                        // used to live here was invisible on the chip and let every key through to
                        // the document behind it.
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
                            egui::FontId::proportional(11.5),
                            if close_response.hovered() { theme::card() } else { theme::text3() },
                        );
                        close_response.clone().on_hover_text(i18n::t("menu-close-tab"));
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

                    if self.settings_page.open {
                        close_settings = super::settings_tab::chip(ui, &i18n::t("settings-title"));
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

        if close_settings {
            self.close_settings();
            return;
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
