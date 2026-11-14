//! One row of a menu: the label on the left, the shortcut right-aligned in grey, so the
//! accelerator column lines up for every item without padding with spaces.

use crate::*;

/// The narrowest a row may get: the width every row used to be.
///
/// It is also the fallback while egui measures a popup it has not shown yet — on that sizing
/// pass the area has no size, so `available_width` is zero and a row would collapse.
const MIN_ROW: f32 = 160.0;

/// The widest a row may get, so one long popup cannot stretch the whole menu across the window.
const MAX_ROW: f32 = 420.0;

/// Where the label starts, measured from the row's left edge.
///
/// It is egui's own menu `button_padding.x`, so a custom row and a native menu button beside it
/// put their text in the same column — a submenu's rows then line up with its parent's.
const TEXT_INSET: f32 = 12.0;

/// The row width that fills the popup, falling back to `MIN_ROW` when there is nothing to fill.
fn row_width(ui: &egui::Ui) -> f32 {
    let available = ui.available_width();
    if available.is_finite() { available.clamp(MIN_ROW, MAX_ROW) } else { MIN_ROW }
}

impl App {
    /// The content width of every menu popup.
    ///
    /// A popup's width has to be decided before anything is laid out in it: egui offers a brand
    /// new popup the width of the whole screen as its "available" width, so one full-width child
    /// (a separator, or a row that fills the popup) would freeze the popup at that width for the
    /// rest of the session. Fixing the width here is what lets the rows below fill it.
    pub(crate) const MENU_W: f32 = 200.0;

    /// Draw one row; `true` when the reader picked it.
    pub(crate) fn menu_row(ui: &mut egui::Ui, label: &str, shortcut: &str) -> bool {
        let width = row_width(ui);
        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(width, 26.0), egui::Sense::click());
        if response.hovered() {
            ui.painter().rect_filled(rect, theme::radius_sm(), theme::hover());
        }
        ui.painter().text(
            rect.left_center() + egui::vec2(TEXT_INSET, 0.0),
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(12.5),
            theme::text(),
        );
        if !shortcut.is_empty() {
            ui.painter().text(
                rect.right_center() - egui::vec2(TEXT_INSET, 0.0),
                egui::Align2::RIGHT_CENTER,
                shortcut,
                egui::FontId::proportional(11.5),
                theme::text3(),
            );
        }
        response.clicked()
    }
}
