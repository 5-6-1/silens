//! The 排版 sheet: the window's family, size and wrapping.
//!
//! One choice for every page, written to `[window]`: both sides of a document read the same
//! values, so a change here moves the render side and the edit side together.

use crate::*;

/// What the sheet can change, kept while it is open so 取消 can put it back.
///
/// Both halves are here because both can move: a suffix rule the sheet shadows (a hand-written
/// override is dropped when the sheet names the value it was shadowing) and the window's own three.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TypographyBackup {
    pub(crate) values: Vec<configure::ParameterValues>,
    pub(crate) font_size: f32,
    pub(crate) font: u8,
    pub(crate) wrap: bool,
}

impl TypographyBackup {
    /// Everything the sheet may touch, as it is now.
    pub(crate) fn of(app: &App) -> Self {
        Self {
            values: app.config_values.clone(),
            font_size: app.settings.font_size,
            font: app.settings.font,
            wrap: app.settings.wrap,
        }
    }
}

impl App {
    /// The 排版 sheet: family, size and wrapping of the active configuration.
    pub(crate) fn typography_panel(&mut self, ctx: &egui::Context) {
        if !self.show_typography || self.show_font_picker {
            return;
        }
        let mut close = false;
        let response = egui::Modal::new(egui::Id::unique("typography-modal")).show(ctx, |ui| {
            ui.set_min_width(330.0);
            // The sheet writes the window, so naming the configuration in front would promise a
            // per-file change it no longer makes.
            ui.label(egui::RichText::new("排版 · 本窗口").size(14.0));
            ui.label(
                egui::RichText::new("改这里会写入窗口设置：全部文件类型共用同一组值")
                    .size(11.5)
                    .color(theme::text3()),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("字体").size(12.0).color(theme::text2()));
                for family in crate::app::typography::Family::ALL {
                    let current = crate::app::typography::Family::from_code(self.value("font"));
                    if ui.selectable_label(current == family, family.label()).clicked() {
                        self.set_value("font", family.code());
                    }
                }
            });
            // The chosen face is named the way the font names itself, and picked from a
            // searchable list rather than typed, so a name is never a guess.
            if crate::app::typography::Family::from_code(self.value("font"))
                == crate::app::typography::Family::Custom
            {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("字体名").size(12.0).color(theme::text2()));
                    let label = self
                        .font_file
                        .as_deref()
                        .map(Self::face_label)
                        .unwrap_or_else(|| "（未选）".to_owned());
                    ui.label(egui::RichText::new(label).size(12.0));
                    if ui.button("选择字体…").clicked() {
                        self.show_font_picker = true;
                        self.font_query.clear();
                    }
                });
            }
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("字号").size(12.0).color(theme::text2()));
                // The same drawn stepper the theme popup uses: a bare `ui.button("−")` gave a
                // twelve-point glyph a twelve-point target, and the two ends moved about as the
                // number between them grew and shrank.
                let size = self.value("size");
                if Self::step_button(ui, "−", size > 10.0) {
                    self.set_value("size", (size - 1.0).clamp(10.0, 28.0));
                }
                ui.add_sized(
                    [18.0, 22.0],
                    egui::Label::new(
                        egui::RichText::new(format!("{}", size.round() as i32)).size(12.0),
                    ),
                );
                if Self::step_button(ui, "+", size < 28.0) {
                    self.set_value("size", (size + 1.0).clamp(10.0, 28.0));
                }
                let mut wrap = self.settings.wrap;
                if ui.checkbox(&mut wrap, "自动换行").changed() {
                    self.set_value("wrap", if wrap { 1.0 } else { 0.0 });
                }
            });
            ui.add_space(6.0);
            // Brightness is a property of the window, not of a configuration, so it sits here as
            // the one global control: a menu closes on any click inside it, which made a two-press
            // stepper impossible in the theme submenu.
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("界面亮度").size(12.0).color(theme::text2()));
                let mut value = self.settings.brightness as f32;
                let bounds = (theme::BRIGHTNESS_MIN as f32, theme::BRIGHTNESS_MAX as f32);
                let changed = Self::stepper(ui, &mut value, bounds.0, bounds.1);
                // A stepper with no scale says "somewhere between dim and bright"; the range is
                // what tells a reader whether two presses is most of it or none of it.
                ui.label(
                    egui::RichText::new(format!("{}–{}", bounds.0 as i32, bounds.1 as i32))
                        .size(10.5)
                        .color(theme::text3()),
                );
                if changed {
                    self.settings.brightness = value.round() as i32;
                    self.settings.save();
                    let choice = theme::Choice::from_settings(&self.settings);
                    theme::use_choice(ui.ctx(), &choice);
                    self.render = None;
                }
            });
            ui.add_space(6.0);
            // A specimen in the current body font: the same call the viewer makes, so what is
            // shown here is what the document will use.
            let font = self.body_font();
            ui.label(
                egui::RichText::new("字体预览 Aa 0123 中文示例").font(font).color(theme::text()),
            );
            ui.add_space(10.0);
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button("取消").clicked() {
                    self.cancel_typography();
                    close = true;
                }
                if ui.button("完成").clicked() {
                    self.typography_backup = None;
                    close = true;
                }
            });
        });
        if response.should_close() || close {
            self.show_typography = false;
            self.typography_backup = None;
        }
    }

    /// Put back the values the sheet opened with.
    fn cancel_typography(&mut self) {
        if let Some(backup) = self.typography_backup.take() {
            self.config_values = backup.values;
            self.settings.font_size = backup.font_size;
            self.settings.font = backup.font;
            self.settings.wrap = backup.wrap;
            self.typography_changed = true;
        }
    }

    /// The face picker: a search box, the list of families, and a specimen.
    ///
    /// A click applies the face at once — the panel behind already shows the real document,
    /// so a confirmation step would only add a state to forget about.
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
                            // Typing a name is also a question: "does this machine have
                            // this font?". Answering it is the useful reply.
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
                let family = crate::app::typography::Family::Custom.font_id(16.0);
                ui.label(egui::RichText::new("字体预览 Aa 0123 中文示例").font(family));
            });

        if let Some(file) = picked {
            self.set_font_file(Some(file));
            self.set_value("font", crate::app::typography::Family::Custom.code());
            self.show_font_picker = false;
        } else if close {
            self.show_font_picker = false;
        }
    }
    /// The family name a face file calls itself, or the file name when the name table is
    /// unreadable — a label that is wrong is worse than one that is merely ugly.
    fn face_label(file: &str) -> String {
        crate::app::font_names::installed()
            .iter()
            .find(|(_, face)| face == file)
            .map_or_else(|| file.to_owned(), |(name, _)| name.clone())
    }

    /// The value this sheet shows: the one the page is actually drawn with.
    ///
    /// Size and family are the window's (`[window] font_size`, `[window] font`). A configuration
    /// may still override them by hand, and then the override is what draws, so the override is
    /// what the number has to say.
    fn value(&self, key: &'static str) -> f32 {
        match key {
            "size" => self.body_size(),
            "font" => self.active_value("font").unwrap_or(self.settings.font as f32),
            _ => 0.0,
        }
    }

    /// Set it, clamped to the parameter's own range.
    fn set_value(&mut self, key: &'static str, value: f32) {
        let bounds = CONFIGURES
            .iter()
            .filter_map(|configure| configure.parameters().into_iter().find(|p| p.key == key))
            .next();
        let value = match bounds {
            Some(parameter) => value.clamp(parameter.min, parameter.max),
            None => value,
        };
        // Typography is the reader's choice about the window, not about one file type: a size
        // chosen in 排版 used to be copied into every configuration, so the line outranked
        // `[window]` and a global property read back as a per-file one. The sheet writes the
        // window, and an override written by hand goes with the value it was shadowing.
        match key {
            "size" => self.settings.font_size = value,
            "font" => self.settings.font = value.round().clamp(0.0, 3.0) as u8,
            "wrap" => self.settings.wrap = value >= 0.5,
            _ => {}
        }
        let index = self.resolved_config();
        if let Some(values) = self.config_values.get_mut(index) {
            values.remove(key);
        }
        self.typography_changed = true;
        self.settings.save();
    }

    /// Choose the system face, reloading the font stack so it takes effect at once.
    fn set_font_file(&mut self, face: Option<String>) {
        self.font_file = face;
        self.typography_changed = true;
        self.fonts_dirty = true;
    }
}

impl App {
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

#[cfg(test)]
#[path = "typography_panel_tests.rs"]
mod typography_panel_tests;
