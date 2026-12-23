//! Numeric rows for a popup that stays open while a number is changed.

use super::menu_row::{SLOT, TEXT_INSET, fitted_label, painter_width};
use crate::*;

/// Room kept on the right for `−  value  +`: two 20-point targets, a 24-point number and
/// air between them, ending at the menu's own right inset.
const FOOT: f32 = 72.0;
const BUTTON: f32 = 20.0;
const NUMBER: f32 = 24.0;
const GAP: f32 = 2.0;
const RIGHT_INSET: f32 = 4.0;

/// A stepper row asks for room for its label *and* its controls. The menu's normal rows only
/// measure text, so sharing their width left a long label underneath `− number +` and hid the
/// value. It still caps at the menu width: a long translation is shortened before the controls.
fn stepper_width(ui: &egui::Ui, label: &str) -> f32 {
    let natural = TEXT_INSET + SLOT + painter_width(ui, label, 12.5) + 4.0 + FOOT;
    let offered = ui.available_width();
    let settled = offered.is_finite() && offered <= App::MENU_W + 8.0;
    if settled { offered.max(natural).min(App::MENU_W) } else { natural.min(App::MENU_W) }
}

impl App {
    /// A labelled `− number +` row; `true` when the number was changed in any of its three ways.
    pub(crate) fn menu_step_row(
        ui: &mut egui::Ui, glyph: Option<super::icons::Glyph>, label: &str, value: &mut f32,
        min: f32, max: f32,
    ) -> bool {
        let width = stepper_width(ui, label);
        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 26.0), egui::Sense::hover());
        if let Some(glyph) = glyph {
            super::icons::paint(
                ui.painter(),
                super::icons::slot(rect, TEXT_INSET),
                glyph,
                theme::text2(),
            );
        }
        // Laid out from the right edge, so the control does not move as the number grows.
        let right = rect.right() - RIGHT_INSET;
        let plus = egui::Rect::from_min_max(
            egui::pos2(right - BUTTON, rect.center().y - 11.0),
            egui::pos2(right, rect.center().y + 11.0),
        );
        let minus_right = plus.left() - GAP;
        let minus = egui::Rect::from_min_max(
            egui::pos2(minus_right - BUTTON, plus.top()),
            egui::pos2(minus_right, plus.bottom()),
        );
        let number = egui::Rect::from_min_max(
            egui::pos2(minus.left() - GAP - NUMBER, rect.top() + 2.0),
            egui::pos2(minus.left() - GAP, rect.bottom() - 2.0),
        );
        let label_x = rect.left() + TEXT_INSET + SLOT;
        let label = fitted_label(ui, label, 12.5, number.left() - 4.0 - label_x);
        ui.painter().text(
            egui::pos2(label_x, rect.center().y),
            egui::Align2::LEFT_CENTER,
            &label,
            egui::FontId::proportional(12.5),
            theme::text(),
        );
        let mut changed = false;
        if Self::step_at(ui, plus, "+", &label, *value < max) {
            *value = (*value + 1.0).min(max);
            changed = true;
        }
        if Self::step_at(ui, minus, "−", &label, *value > min) {
            *value = (*value - 1.0).max(min);
            changed = true;
        }
        let response = ui
            .put(number, egui::DragValue::new(value).speed(0.25).range(min..=max).max_decimals(0));
        if response.changed() {
            *value = value.round().clamp(min, max);
            changed = true;
        }
        changed
    }

    /// One drawn end of a stepper; the row label keeps each pair's widget ids apart.
    fn step_at(
        ui: &mut egui::Ui, rect: egui::Rect, glyph: &str, salt: &str, enabled: bool,
    ) -> bool {
        let id = ui.scope_id().with(("step", salt, glyph));
        let response = ui.interact(rect, id, egui::Sense::click());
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
        enabled && response.clicked()
    }
}
