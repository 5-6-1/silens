//! Appearance: the window's family, size and brightness — and the sheet that picks a family.
//!
//! All three are properties of the window, not of a configuration, so they live in one place: the
//! 视图 popup. 字体 names its answer in the grey column and opens a sheet of specimens, because a
//! family name says nothing about how it reads; 字号 and 页面亮度 are steppers whose number can be
//! typed — which is why that popup stays open when a press lands inside it.

use crate::app::typography::Family;
use crate::*;

impl App {
    /// The family the page is drawn with, as the 视图 popup names it in its grey column.
    pub(crate) fn family_label(&self) -> String {
        let code = self.active_value("font").unwrap_or(self.settings.font as f32);
        let family = Family::from_code(code);
        if family == Family::Custom {
            return self
                .font_file
                .as_deref()
                .map(Self::face_label)
                .unwrap_or_else(|| family.label().to_owned());
        }
        family.label().to_owned()
    }

    /// Choose the family for the window; a hand-written override goes with the value it shadowed.
    pub(crate) fn set_family(&mut self, family: Family) {
        self.settings.font = family.code().round().clamp(0.0, 3.0) as u8;
        self.drop_override("font");
        self.typography_changed = true;
        self.settings.save();
    }

    /// Set the body size for the window.
    pub(crate) fn set_body_size(&mut self, size: f32) {
        self.settings.font_size = size.clamp(10.0, 28.0);
        self.drop_override("size");
        self.typography_changed = true;
        self.settings.save();
    }

    /// Set the brightness of the window and repaint with it.
    pub(crate) fn set_brightness(&mut self, value: i32, ctx: &egui::Context) {
        self.settings.brightness = value.clamp(theme::BRIGHTNESS_MIN, theme::BRIGHTNESS_MAX);
        self.settings.save();
        let choice = theme::Choice::from_settings(&self.settings);
        theme::use_choice(ctx, &choice);
        self.render = None;
    }

    /// Drop the active configuration's hand-written value for `key`.
    ///
    /// A size chosen here is the window's, and a `typography.<配置> = size=…` line that outranked
    /// it would make the number in the popup a lie.
    fn drop_override(&mut self, key: &'static str) {
        let index = self.resolved_config();
        if let Some(values) = self.config_values.get_mut(index) {
            values.remove(key);
        }
    }

    /// The 字体 sheet: every family drawn in itself, then the face the reader added.
    pub(crate) fn font_sheet(&mut self, ctx: &egui::Context) {
        if !self.show_font_sheet {
            return;
        }
        let mut open = true;
        let mut chosen: Option<Family> = None;
        let mut pick = false;
        egui::Window::new("字体")
            .open(&mut open)
            .fixed_size([430.0, 268.0])
            .resizable(false)
            .collapsible(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new("每一种都用自己的字画出名字")
                        .size(11.5)
                        .color(theme::text3()),
                );
                ui.add_space(6.0);
                let code = self.active_value("font").unwrap_or(self.settings.font as f32);
                let current = Family::from_code(code);
                // Measured once: a row that allocates a wider chip than the last would otherwise
                // widen the next row's `available_width`, and the four chips ended 6 px apart.
                let width = ui.available_width();
                for family in Family::ALL {
                    if family_row(ui, family, current == family, width) {
                        chosen = Some(family);
                    }
                }
                ui.add_space(4.0);
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("自定义").size(12.0).color(theme::text2()));
                    let label = self
                        .font_file
                        .as_deref()
                        .map(Self::face_label)
                        .unwrap_or_else(|| "（未选）".to_owned());
                    ui.label(egui::RichText::new(label).size(12.0).color(theme::text3()));
                    if ui.button("选择字体…").clicked() {
                        pick = true;
                    }
                });
                ui.add_space(4.0);
                ui.separator();
                let font = self.body_font();
                ui.label(
                    egui::RichText::new("字体预览 Aa 0123 中文示例")
                        .font(font)
                        .color(theme::text()),
                );
            });
        if let Some(family) = chosen {
            self.set_family(family);
        }
        if pick {
            self.show_font_picker = true;
            self.font_query.clear();
        }
        if !open {
            self.show_font_sheet = false;
        }
    }

    /// Choose the system face, reloading the font stack so it takes effect at once.
    pub(crate) fn set_font_file(&mut self, face: Option<String>) {
        self.font_file = face;
        self.typography_changed = true;
        self.fonts_dirty = true;
    }

    /// The family name a face file calls itself, or the file name when the name table is
    /// unreadable — a label that is wrong is worse than one that is merely ugly.
    pub(crate) fn face_label(file: &str) -> String {
        crate::app::font_names::installed()
            .iter()
            .find(|(_, face)| face == file)
            .map_or_else(|| file.to_owned(), |(name, _)| name.clone())
    }

    /// Rebuild the font stack after a face change.
    ///
    /// Every shaped row points into the font atlas that is about to be replaced, so the row
    /// caches and the wrap maps are dropped: reusing them is what painted garbage after a
    /// face change, and only a size change used to shake the stale glyphs loose.
    pub(crate) fn rebuild_fonts(&mut self, ctx: &egui::Context) {
        crate::app::fonts::install_fonts(ctx, self.font_file.as_deref());
        for state in &mut self.state {
            state.view.rows.clear();
            state.view.wrap_cache = None;
        }
        ctx.request_repaint();
    }

    /// The face picker: a search box, the list of installed faces, and a specimen.
    ///
    /// A click applies the face at once — the page behind already shows the real document, so a
    /// confirmation step would only add a state to forget about.
    pub(crate) fn font_picker(&mut self, ctx: &egui::Context) {
        if !self.show_font_picker {
            return;
        }
        const WIDTH: f32 = 470.0;
        const LIST: f32 = 260.0;
        let mut picked: Option<String> = None;
        let mut close = false;
        egui::Window::new("选择字体")
            .fixed_size([WIDTH, LIST + 140.0])
            .resizable(false)
            .collapsible(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                // A bar you can grab: egui's default is three points wide.
                ui.spacing_mut().scroll.bar_width = 12.0;
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("✕").clicked() {
                            close = true;
                        }
                    });
                });
                ui.add(
                    egui::TextEdit::singleline(&mut self.font_query)
                        .hint_text("搜索字体名")
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(6.0);
                ui.separator();

                let query = self.font_query.trim().to_lowercase();
                let current = self.font_file.clone().unwrap_or_default();
                egui::ScrollArea::vertical()
                    .id_salt("font-list")
                    .max_height(LIST)
                    .min_scrolled_height(LIST)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let width = ui.available_width();
                        let mut shown = 0;
                        for (name, file) in crate::app::font_names::installed() {
                            if !query.is_empty() && !name.to_lowercase().contains(&query) {
                                continue;
                            }
                            shown += 1;
                            if picker_row(ui, name, *file == current, width) {
                                picked = Some(file.clone());
                            }
                        }
                        if shown == 0 {
                            // Typing a name is also a question: "does this machine have this
                            // font?". Answering it is the useful reply.
                            let text = if query.is_empty() {
                                "没有可用的字体".to_owned()
                            } else {
                                format!("本机没有安装「{}」", self.font_query.trim())
                            };
                            ui.label(egui::RichText::new(text).size(12.0).color(theme::text3()));
                        }
                    });

                ui.separator();
                let preview = self
                    .font_file
                    .as_deref()
                    .map(Self::face_label)
                    .unwrap_or_else(|| "（未选）".to_owned());
                ui.label(
                    egui::RichText::new(format!("预览 · {preview}"))
                        .size(11.5)
                        .color(theme::text3()),
                );
                let family = Family::Custom.font_id(16.0);
                ui.label(egui::RichText::new("字体预览 Aa 0123 中文示例").font(family));
            });

        if let Some(file) = picked {
            self.set_font_file(Some(file));
            self.set_family(Family::Custom);
            self.show_font_picker = false;
        } else if close {
            self.show_font_picker = false;
        }
    }
}

/// One row of the font list: the whole width is the target and the label starts on the left.
fn picker_row(ui: &mut egui::Ui, name: &str, selected: bool, width: f32) -> bool {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 20.0), egui::Sense::click());
    if selected || response.hovered() {
        let colour = if selected {
            ui.visuals().selection.bg_fill
        } else {
            ui.visuals().widgets.hovered.bg_fill
        };
        theme::paint_chip(ui.painter(), rect, colour);
    }
    let text = if selected { ui.visuals().strong_text_color() } else { ui.visuals().text_color() };
    ui.painter().text(
        rect.left_center() + egui::vec2(8.0, 0.0),
        egui::Align2::LEFT_CENTER,
        name,
        egui::FontId::proportional(13.0),
        text,
    );
    response.clicked()
}

/// One family in the sheet, drawn in itself: a specimen is the only honest label.
fn family_row(ui: &mut egui::Ui, family: Family, selected: bool, width: f32) -> bool {
    let width = width.max(200.0);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 34.0), egui::Sense::click());
    if selected || response.hovered() {
        let colour = if selected {
            ui.visuals().selection.bg_fill
        } else {
            ui.visuals().widgets.hovered.bg_fill
        };
        theme::paint_chip(ui.painter(), rect, colour);
    }
    let text = if selected { ui.visuals().strong_text_color() } else { ui.visuals().text_color() };
    ui.painter().text(
        rect.left_center() + egui::vec2(10.0, 0.0),
        egui::Align2::LEFT_CENTER,
        family.label(),
        egui::FontId::proportional(12.5),
        text,
    );
    ui.painter().text(
        rect.right_center() - egui::vec2(12.0, 0.0),
        egui::Align2::RIGHT_CENTER,
        "Aa 0123 中文示例",
        family.font_id(15.0),
        text,
    );
    response.clicked()
}

#[cfg(test)]
#[path = "appearance_tests.rs"]
mod appearance_tests;
