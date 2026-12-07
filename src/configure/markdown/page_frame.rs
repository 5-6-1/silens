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

/// Report a frame a reader would feel, when asked to: how long the draw took and how big the
/// picture was. The way to tell a slow page from a slow backend.
pub(super) fn slow(started: std::time::Instant, runs: usize) {
    let ms = started.elapsed().as_secs_f64() * 1000.0;
    if ms > 8.0 && std::env::var_os("JUST_OPEN_TIMING").is_some() {
        eprintln!("[markdown] draw={ms:.1} ms runs={runs}");
    }
}
