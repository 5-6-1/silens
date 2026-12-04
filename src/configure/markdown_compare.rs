//! The source strip beside the rendered page.
//!
//! Split out of `markdown/mod.rs` to keep that file inside the line budget; the drawing itself is
//! the shared [`crate::app::view::companion`] column, which every page configuration will use.

use egui::Ui;

impl super::markdown::MarkdownRender {
    /// How much of the body the source strip takes, or `0.0` when the reader has not asked for it.
    ///
    /// The page's own outline steps aside while the strip is shown: two side columns would leave
    /// no page in the middle.
    pub(super) fn source_width(&self, ctx: &egui::Context, total: f32) -> f32 {
        match crate::app::view::companion::wanted(ctx) {
            false => 0.0,
            true => crate::app::view::companion::width(total),
        }
    }

    /// The strip itself, drawn in the band the page left free on its right.
    ///
    /// Read-only for now: typing in it needs a second set of the view's caches, which is the next
    /// step (see `docs/companion-column.md`).
    pub(super) fn source_strip(
        &mut self, ui: &mut Ui, source: f32, text: &str, palette: &crate::theme::Palette,
    ) {
        let strip = egui::Rect::from_min_size(
            egui::pos2(ui.max_rect().right() - source, ui.max_rect().top()),
            egui::vec2(source, ui.max_rect().height()),
        );
        let mut side_ui = ui.new_child(
            egui::UiBuilder::new().max_rect(strip).layout(egui::Layout::top_down(egui::Align::Min)),
        );
        side_ui.set_clip_rect(strip);
        let _ = crate::app::view::companion::show(&mut side_ui, source, text, palette);
    }
}

/// The child `Ui` the page draws into: its own measure, so the strip right of it keeps the
/// scrollbar and the code to itself.
pub(super) fn page_area(ui: &mut Ui, total: f32, pad: f32) -> Ui {
    // From where the layout already stands (the left air has been spent), not from the row's edge:
    // a page that ignored its own margin would start hard against the window.
    let rect = egui::Rect::from_min_size(
        ui.cursor().min,
        egui::vec2((total + pad).max(1.0), ui.max_rect().height()),
    );
    let mut page = ui.new_child(
        egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::top_down(egui::Align::Min)),
    );
    page.set_clip_rect(rect);
    page
}
