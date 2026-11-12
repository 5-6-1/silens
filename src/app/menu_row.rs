//! One row of a menu: the label on the left, the shortcut right-aligned in grey, so the
//! accelerator column lines up for every item without padding with spaces.

use crate::*;

impl App {
    /// Draw one row; `true` when the reader picked it.
    pub(crate) fn menu_row(ui: &mut egui::Ui, label: &str, shortcut: &str) -> bool {
        let width = 160.0;
        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(width, 26.0), egui::Sense::click());
        if response.hovered() {
            ui.painter().rect_filled(rect, theme::radius_sm(), theme::hover());
        }
        ui.painter().text(
            rect.left_center() + egui::vec2(10.0, 0.0),
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(12.5),
            theme::text(),
        );
        if !shortcut.is_empty() {
            ui.painter().text(
                rect.right_center() - egui::vec2(10.0, 0.0),
                egui::Align2::RIGHT_CENTER,
                shortcut,
                egui::FontId::proportional(11.5),
                theme::text3(),
            );
        }
        response.clicked()
    }
}
