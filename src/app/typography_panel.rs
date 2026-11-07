//! The 排版 sheet: the family, size and wrapping of one configuration.
//!
//! Editing the configuration rather than the tab is what keeps the two sides identical: both
//! read the same values, so a change here moves the render side and the edit side together.

use crate::*;

impl App {
    /// The 排版 sheet: family, size and wrapping of the active configuration.
    pub(crate) fn typography_panel(&mut self, ctx: &egui::Context) {
        if !self.show_typography || self.show_font_picker {
            return;
        }
        let index = self.resolved_config();
        let name = CONFIGURES[index].name().to_owned();
        let response = egui::Modal::new(egui::Id::unique("typography-modal")).show(ctx, |ui| {
            ui.set_min_width(330.0);
            ui.label(egui::RichText::new(format!("排版 · {name}")).size(14.0));
            ui.label(
                egui::RichText::new("该配置的渲染侧与编辑侧共用这组值")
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
                        self.pending_font = self.font_file.clone();
                    }
                });
            }
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("字号").size(12.0).color(theme::text2()));
                if ui.button("−").clicked() {
                    let size = self.value("size");
                    self.set_value("size", (size - 1.0).clamp(10.0, 28.0));
                }
                ui.label(format!("{}", self.value("size").round() as i32));
                if ui.button("+").clicked() {
                    let size = self.value("size");
                    self.set_value("size", (size + 1.0).clamp(10.0, 28.0));
                }
                let mut wrap = self.value("wrap") >= 0.5;
                if ui.checkbox(&mut wrap, "自动换行").changed() {
                    self.set_value("wrap", if wrap { 1.0 } else { 0.0 });
                }
            });
            ui.add_space(6.0);
            // A specimen in the current body font: the same call the viewer makes, so what is
            // shown here is what the document will use.
            let font = self.body_font();
            ui.label(
                egui::RichText::new("字体预览 Aa 0123 中文示例").font(font).color(theme::text()),
            );
        });
        if response.should_close() {
            self.show_typography = false;
        }
    }

    /// The face picker: a search box, the list of families, and a specimen.
    ///
    /// Drawn in a `Area` of a size chosen here rather than a modal or a window: both of those
    /// size themselves to their content, and a list whose length changes with the query would
    /// resize the dialog while the reader types in it.
    pub(crate) fn font_picker(&mut self, ctx: &egui::Context) {
        if !self.show_font_picker {
            return;
        }
        const WIDTH: f32 = 420.0;
        const HEIGHT: f32 = 380.0;
        let screen = ctx
            .input(|input| input.raw.screen_rect)
            .unwrap_or(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1100.0, 620.0)));
        let pos = (screen.center() - egui::vec2(WIDTH, HEIGHT) * 0.5).clamp(
            screen.min + egui::vec2(8.0, 8.0),
            (screen.max - egui::vec2(WIDTH, HEIGHT)).max(screen.min + egui::vec2(8.0, 8.0)),
        );
        if std::env::var_os("JUST_OPEN_TIMING").is_some() {
            eprintln!("[picker] screen={screen:?} pos={pos:?}");
        }
        let mut picked: Option<String> = None;
        let mut close = false;
        egui::Area::new(egui::Id::unique("font-picker"))
            .fixed_pos(pos)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::window(ui.style()).show(ui, |ui| {
                    ui.set_width(WIDTH);
                    ui.set_height(HEIGHT);
                    // A bar you can grab: egui's default is three points wide.
                    ui.spacing_mut().scroll.bar_width = 12.0;
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("选择字体").size(14.0));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("✕").clicked() {
                                close = true;
                            }
                        });
                    });
                    ui.add_space(4.0);
                    ui.add(
                        egui::TextEdit::singleline(&mut self.font_query)
                            .hint_text("搜索字体名")
                            .desired_width(WIDTH),
                    );
                    ui.add_space(4.0);
                    ui.separator();

                    let query = self.font_query.trim().to_lowercase();
                    let current = self.font_file.clone().unwrap_or_default();
                    // Height of the list is whatever the specimen leaves behind.
                    let list_height = (ui.available_height() - 118.0).max(120.0);
                    egui::ScrollArea::vertical()
                        .id_salt("font-list")
                        .max_height(list_height)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let width = ui.available_width();
                            let mut shown = 0;
                            for (name, file) in crate::app::font_names::installed() {
                                if !query.is_empty() && !name.to_lowercase().contains(&query) {
                                    continue;
                                }
                                shown += 1;
                                let chosen = self
                                    .pending_font
                                    .as_ref()
                                    .map_or(*file == current, |pending| pending == file);
                                if picker_row(ui, name, chosen, width) {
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
                                ui.label(
                                    egui::RichText::new(text).size(12.0).color(theme::text3()),
                                );
                            }
                        });

                    ui.separator();
                    let pending = self.pending_font.clone();
                    let preview = pending
                        .clone()
                        .or_else(|| self.font_file.clone())
                        .as_deref()
                        .map(Self::face_label)
                        .unwrap_or_else(|| "（未选）".to_owned());
                    ui.label(
                        egui::RichText::new(format!("预览 · {preview}"))
                            .size(11.5)
                            .color(theme::text3()),
                    );
                    // The specimen follows the pending face, so the reader sees the choice
                    // before committing the whole document to it.
                    let specimen_family = if pending.is_some() {
                        crate::app::typography::Family::Custom.font_id(16.0)
                    } else {
                        self.body_font()
                    };
                    ui.label(
                        egui::RichText::new("字体预览 Aa 0123 中文示例").font(specimen_family),
                    );
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        let ready = pending.is_some();
                        let apply = ui.add_enabled(ready, egui::Button::new("应用"));
                        if apply.clicked() {
                            if let Some(face) = pending.clone() {
                                self.set_font_file(Some(face));
                                self.set_value(
                                    "font",
                                    crate::app::typography::Family::Custom.code(),
                                );
                            }
                            self.show_font_picker = false;
                        }
                        if ui.button("取消").clicked() {
                            close = true;
                        }
                    });
                });
            });

        if let Some(file) = picked {
            self.pending_font = Some(file);
        } else if close {
            self.pending_font = None;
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

    /// The active configuration's value for a parameter, or its default.
    fn value(&self, key: &'static str) -> f32 {
        let index = self.resolved_config();
        if let Some(value) = self.config_values.get(index).and_then(|values| values.get(key)) {
            return *value;
        }
        CONFIGURES[index]
            .parameters()
            .into_iter()
            .find(|parameter| parameter.key == key)
            .map_or(0.0, |parameter| parameter.default)
    }

    /// Set it, clamped to the parameter's own range.
    fn set_value(&mut self, key: &'static str, value: f32) {
        let index = self.resolved_config();
        let bounds =
            CONFIGURES[index].parameters().into_iter().find(|parameter| parameter.key == key);
        let value = match bounds {
            Some(parameter) => value.clamp(parameter.min, parameter.max),
            None => value,
        };
        self.config_values[index].insert(key, value);
        self.typography_changed = true;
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
            state.rows.clear();
            state.wrap_cache = None;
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
        ui.painter().rect_filled(rect, 3.0, colour);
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
