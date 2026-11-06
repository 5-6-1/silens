//! The 排版 sheet: the family, size and wrapping of one configuration.
//!
//! Editing the configuration rather than the tab is what keeps the two sides identical: both
//! read the same values, so a change here moves the render side and the edit side together.

use crate::*;

impl App {
    /// The 排版 sheet: family, size and wrapping of the active configuration.
    pub(crate) fn typography_panel(&mut self, ctx: &egui::Context) {
        if !self.show_typography {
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

    /// The searchable list of installed faces.
    ///
    /// It is a separate modal so the wheel and the keyboard belong to it while it is open: the
    /// viewer reads raw events, and an open list that shares them would scroll the document.
    pub(crate) fn font_picker(&mut self, ctx: &egui::Context) {
        if !self.show_font_picker {
            return;
        }
        let response = egui::Modal::new(egui::Id::unique("font-picker-modal")).show(ctx, |ui| {
            ui.set_min_width(340.0);
            ui.label(egui::RichText::new("选择字体").size(14.0));
            ui.add_space(4.0);
            let search = ui.add(
                egui::TextEdit::singleline(&mut self.font_query)
                    .hint_text("搜索字体名")
                    .desired_width(f32::INFINITY),
            );
            let _ = search;
            ui.add_space(4.0);
            let query = self.font_query.to_lowercase();
            let current = self.font_file.clone().unwrap_or_default();
            egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                let mut shown = 0;
                for (name, file) in crate::app::font_names::installed() {
                    if !query.is_empty() && !name.to_lowercase().contains(&query) {
                        continue;
                    }
                    shown += 1;
                    let selected = *file == current;
                    let label = egui::RichText::new(name).size(12.5);
                    if ui.selectable_label(selected, label).clicked() {
                        self.set_font_file(Some(file.clone()));
                        self.set_value("font", crate::app::typography::Family::Custom.code());
                        self.show_font_picker = false;
                    }
                }
                if shown == 0 {
                    ui.label(
                        egui::RichText::new("没有匹配的字体").size(12.0).color(theme::text3()),
                    );
                }
            });
        });
        if response.should_close() {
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
