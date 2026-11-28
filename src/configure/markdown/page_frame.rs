//! The two things the scroll area does around the page: report a height, and admit when the
//! picture is behind the file.

use super::page::Page;

/// Tell the scroll area how tall the page is, and mark the corner when the picture is stale.
///
/// A scroll area measures the height its content asks for, and this page asks for none: it is
/// placed by absolute rectangles. Without this the range to scroll over would be empty and the
/// page could not move at all. The last line keeps a hand's width of air below it, so scrolling
/// to the end leaves it whole instead of flush against the edge of the window.
pub(super) fn report(
    ui: &mut egui::Ui, page: &Page, source: &str, start: egui::Pos2, bottom: f32,
    palette: &crate::theme::Palette,
) {
    let used = (bottom - start.y).max(1.0) + 12.0;
    ui.allocate_exact_size(egui::vec2(ui.available_width(), used), egui::Sense::hover());
    // The page is a projection, so it can lag twice over: the file may say something the page has
    // not drawn yet, and the reader may have typed marks the page has not rendered yet. Both are
    // "this is not the page you would get from the file", so both say so.
    if page.stale(source) || page.typing_marks() {
        ui.painter().text(
            ui.max_rect().right_top() + egui::vec2(-10.0, 24.0),
            egui::Align2::RIGHT_TOP,
            "未刷新",
            egui::FontId::proportional(12.0),
            palette.text3,
        );
    }
}
