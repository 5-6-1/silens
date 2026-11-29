//! What the scroll area does around the page: report a height, so the page can be scrolled.
//!
//! A scroll area measures the height its content asks for, and this page asks for none: it is
//! placed by absolute rectangles. Without this the range to scroll over would be empty and the
//! page could not move at all. The last line keeps a hand's width of air below it, so scrolling
//! to the end leaves it whole instead of flush against the edge of the window.

/// Tell the scroll area how tall the page is.
pub(super) fn report(ui: &mut egui::Ui, start: egui::Pos2, bottom: f32) {
    let used = (bottom - start.y).max(1.0) + 12.0;
    ui.allocate_exact_size(egui::vec2(ui.available_width(), used), egui::Sense::hover());
}
