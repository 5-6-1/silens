//! The source column beside the rendered page.
//!
//! Split out of `markdown/mod.rs` to keep that file inside the line budget; the drawing itself is
//! the shared [`crate::app::view::companion`] column, which every page configuration will use.

use egui::Ui;

impl super::markdown::MarkdownRender {
    /// How much of the body the source column takes, or `0.0` when the reader has not asked for it.
    ///
    /// The page's own outline steps aside while the source is shown: two side columns would leave
    /// no page in the middle.
    pub(super) fn source_width(&self, ctx: &egui::Context, total: f32) -> f32 {
        crate::configure::compare_column::width(ctx, self.compare_width, total)
    }

    /// The source on the left, then the divider the reader drags to trade width with the page.
    ///
    /// The column is a text surface of its own: it draws the tab's live buffer with the shared
    /// viewer and takes its own input, so typing here is typing in the file. It keeps its own
    /// scroll and wrap index in the tab's `Pane`, because two surfaces cannot share one offset.
    pub(super) fn source_column(
        &mut self, ui: &mut Ui, view: &mut crate::configure::View<'_>, width: f32,
    ) {
        let row_height = crate::app::view::text_util::row_height(12.0);
        // The page drives this column: the line under the top of the column comes to the top here,
        // and that line is marked, so both sides show the same text in the same place.
        let edge = ui.cursor().min.y;
        let (anchor, band) = match (view.editor.as_deref(), view.side.as_deref()) {
            (Some(editor), Some(side)) => self.follow_row(editor, edge, side.offset, row_height),
            _ => (None, Vec::new()),
        };
        // Only when the page's line changes, so a reader who scrolls the column keeps his place.
        let entered = anchor.filter(|row| self.compare_follow_row != Some(*row));
        if let Some(row) = entered {
            self.compare_follow_row = Some(row);
            if let Some(side) = view.side.as_deref_mut() {
                side.offset = row as f32 * row_height;
            }
        }
        crate::configure::compare_column::column(ui, view, width, &band, true);
    }

    /// The source row the page's top edge is over, and that row's bytes, as the one mark to show.
    ///
    /// `(None, [])` when the page has not drawn anything yet (the first frame), which leaves the
    /// column where it was instead of jumping to the top. When `offset` is not where this row puts
    /// it, the reader scrolled the column himself and the page is left alone.
    fn follow_row(
        &self, editor: &crate::app::edit::doc::Doc, edge: f32, offset: f32, row_height: f32,
    ) -> (Option<usize>, Vec<(usize, usize)>) {
        for drawn in self.page.rects() {
            if drawn.rect.bottom() <= edge {
                continue;
            }
            let at = drawn.run.source.start.min(editor.len());
            let row = editor.line_col(at).0;
            if (offset - row as f32 * row_height).abs() > row_height * 0.5 {
                // The column is not where the page says it should be: the reader moved it.
                return (None, Vec::new());
            }
            let start = editor.index_of(row, 0);
            let end = match row + 1 < editor.line_count() {
                true => editor.index_of(row + 1, 0),
                false => editor.len(),
            };
            return (Some(row), vec![(start, end)]);
        }
        (None, Vec::new())
    }
}

impl super::markdown::MarkdownRender {
    /// Hand the divider's drag back to the shared column.
    pub(super) fn draw_divider(
        &mut self, ui: &mut Ui, width: f32, total: f32, palette: &crate::theme::Palette,
    ) {
        crate::configure::compare_column::draw_divider(
            ui,
            width,
            total,
            palette,
            &mut self.compare_width,
        );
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
