//! The 排版 sheet: the family, size and wrapping of one configuration.
//!
//! Editing the configuration rather than the tab is what keeps the two sides identical:
//! both read the same values, so a change here moves the render side and the edit side
//! together.

use crate::*;

impl App {
    /// The 排版 sheet: family, size and wrapping of the active configuration.
    ///
    /// It edits the configuration, not the tab, because both sides of the view read the
    /// same values — change the family here and the render side and the edit side change
    /// together, which is what keeps them pixel-identical.
    pub(crate) fn typography_panel(&mut self, ctx: &egui::Context) {
        if !self.show_typography {
            return;
        }
        let index = self.resolved_config();
        let name = CONFIGURES[index].name().to_owned();
        let response = egui::Modal::new(egui::Id::unique("typography-modal")).show(ctx, |ui| {
            ui.set_min_width(300.0);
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
        });
        if response.should_close() {
            self.show_typography = false;
        }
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
}
