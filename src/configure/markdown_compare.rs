//! The source column beside the rendered page.
//!
//! Split out of `markdown/mod.rs` to keep that file inside the line budget; the drawing itself is
//! the shared [`crate::app::view::companion`] column, which every page configuration will use.

use egui::Ui;

/// The width of the divider the reader drags, in points.
const DIVIDER: f32 = 7.0;

impl super::markdown::MarkdownRender {
    /// How much of the body the source column takes, or `0.0` when the reader has not asked for it.
    ///
    /// The page's own outline steps aside while the source is shown: two side columns would leave
    /// no page in the middle.
    pub(super) fn source_width(&self, ctx: &egui::Context, total: f32) -> f32 {
        match crate::app::view::companion::wanted(ctx) {
            false => 0.0,
            true => crate::app::view::companion::width_from(total, self.compare_width),
        }
    }

    /// The source on the left, then the divider the reader drags to trade width with the page.
    ///
    /// The source read-only for now, answering the byte the reader clicked in it, if any.
    ///
    /// Typing in it needs a second set of the view's caches, which is the next step (see
    /// `docs/companion-column.md`).
    pub(super) fn source_column(
        &mut self, ui: &mut Ui, width: f32, text: &str, palette: &crate::theme::Palette,
    ) -> Option<usize> {
        // The column takes its space first: a child `Ui` draws but does not advance the row, and a
        // page that started on top of the source would overlap every line of it.
        let (strip, _) = ui.allocate_exact_size(
            egui::vec2(width, ui.available_height().max(400.0)),
            egui::Sense::hover(),
        );
        let mut side_ui = ui.new_child(
            egui::UiBuilder::new().max_rect(strip).layout(egui::Layout::top_down(egui::Align::Min)),
        );
        side_ui.set_clip_rect(strip);
        let clicked = crate::app::view::companion::show(&mut side_ui, width, text, palette);
        // The divider's space is taken here, but it is made draggable after the page is drawn:
        // widgets register in order, and a divider registered before the page loses every press
        // to the text underneath it.
        let (rect, _) = ui.allocate_exact_size(
            egui::vec2(DIVIDER, ui.available_height().max(400.0)),
            egui::Sense::hover(),
        );
        self.compare_divider = Some(rect);
        clicked
    }

    /// Make the divider draggable once everything else is drawn, and paint its line.
    ///
    /// It lives in its own area above the page: a handle registered in the row is behind every
    /// widget the page drew, so each press on it landed in the text instead.
    pub(super) fn draw_divider(
        &mut self, ui: &mut Ui, width: f32, total: f32, palette: &crate::theme::Palette,
    ) {
        let Some(rect) = self.compare_divider else { return };
        let mut moved = None;
        egui::Area::new(egui::Id::unique("just-open/compare-handle"))
            .order(egui::Order::Foreground)
            .fixed_pos(rect.left_top())
            .show(ui.ctx(), |ui| {
                let (handle, response) =
                    ui.allocate_exact_size(rect.size(), egui::Sense::click_and_drag());
                let hot = response.hovered() || response.dragged();
                let mid = handle.center().x;
                ui.painter().rect_filled(
                    egui::Rect::from_min_size(
                        egui::pos2(mid - 0.5, handle.top()),
                        egui::vec2(1.0, handle.height()),
                    ),
                    0.0,
                    if hot { palette.accent } else { palette.border },
                );
                if hot {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                }
                if response.dragged() {
                    moved = Some(
                        (width + response.drag_delta().x).clamp(200.0, (total * 0.7).max(200.0)),
                    );
                }
            });
        if let Some(width) = moved {
            self.compare_width = Some(width);
        }
    }

    /// The child `Ui` the page draws into: what is left once the source has taken its side.
    pub(super) fn page_area(ui: &mut Ui, total: f32, pad: f32) -> Ui {
        // From where the layout already stands (the left air has been spent), not from the row's
        // edge: a page that ignored its own margin would start hard against the window.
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
}
