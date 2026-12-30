//! The `语法` row of the configuration popup: what to colour the open file as.
//!
//! It lives in its own file because the row is a self-contained question — parse the setting, draw
//! one field, write it back and repaint — and the menu that hosts it is already near its line
//! budget.

use crate::*;

impl App {
    /// Draw the `语法` field for `suffix`, if this configuration colours text at all.
    ///
    /// Empty means "ask the suffix"; `text` (or 无/纯文本) means draw it plain; a language name or
    /// extension forces that grammar. Stored per suffix: it is a property of the kind of file.
    pub(crate) fn syntax_row(&mut self, ui: &mut egui::Ui, suffix: Option<&str>) {
        let Some(suffix) = suffix else {
            return;
        };
        let mut value = self.settings.syntax.get(suffix).cloned().unwrap_or_default();
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("语法").size(12.0));
            let edit = ui
                .add(
                    egui::TextEdit::singleline(&mut value)
                        .align(egui::Align2::LEFT_TOP)
                        .id(egui::Id::unique("syntax-hint"))
                        .desired_width(90.0)
                        .hint_text("自动"),
                )
                .on_hover_text(
                    "留空：按扩展名自动识别\n\
                     text：不上色\n\
                     语言：rs / rust / python / cpp …（扩展名或语法名都行）",
                );
            if edit.changed() {
                let value = value.trim().to_owned();
                if value.is_empty() {
                    self.settings.syntax.remove(suffix);
                } else {
                    self.settings.syntax.insert(suffix.to_owned(), value);
                }
                self.settings.save();
                self.refresh_highlight();
                // The body may already have been drawn this frame; ask for the next one now.
                ui.ctx().request_repaint();
            }
        });
    }
}

impl App {
    /// One parameter value: `− n +`, clamped to the parameter's own range.
    ///
    /// Returns whether the value changed. The number itself is a `DragValue`: it drags, and it
    /// takes a typed answer, because stepping 10 → 28 one press at a time is not an edit.
    pub(crate) fn stepper(
        ui: &mut egui::Ui, value: &mut f32, min: f32, max: f32, step: f32, decimals: usize,
    ) -> bool {
        let mut changed = false;
        ui.horizontal(|ui| {
            if Self::step_button(ui, "−", *value > min) {
                *value = (*value - step).max(min);
                changed = true;
            }
            let response = ui.add(
                egui::DragValue::new(value)
                    .speed(0.25 * step)
                    .range(min..=max)
                    .max_decimals(decimals),
            );
            if response.changed() {
                let scale = 10_f32.powi(decimals as i32);
                *value = (*value * scale).round() / scale;
                *value = value.clamp(min, max);
                changed = true;
            }
            if Self::step_button(ui, "+", *value < max) {
                *value = (*value + step).min(max);
                changed = true;
            }
        });
        changed
    }

    /// One end of a stepper: drawn here rather than with `small_button`, because a real button
    /// inside a menu closes the menu on click — one press of `+` and the whole theme popup was
    /// gone, so nudging brightness by two meant opening the menu twice.
    pub(crate) fn step_button(ui: &mut egui::Ui, glyph: &str, enabled: bool) -> bool {
        // A glyph needs a target a hand can hit: 18 points of text was easy to miss by a pixel,
        // which read as a dead button.
        let size = egui::vec2(24.0, 22.0);
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
        if response.hovered() && enabled {
            ui.painter().rect_filled(rect.shrink(1.0), 3.0, ui.visuals().widgets.hovered.bg_fill);
        }
        let colour = if enabled { theme::text() } else { theme::text3() };
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            glyph,
            egui::FontId::proportional(13.0),
            colour,
        );
        if enabled && response.hovered() {
            theme::paint_chip(ui.painter(), rect, theme::hover());
        }
        enabled && response.clicked()
    }
}
