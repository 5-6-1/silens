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
    ///
    /// Returns where the page should scroll to when the reader moved this column himself — the
    /// wheel, or a caret walked with the keys. `None` when the page's own top edge drove the
    /// column this frame, so the two can never take turns pushing each other.
    pub(super) fn source_column(
        &mut self, ui: &mut Ui, view: &mut crate::configure::View<'_>, width: f32,
    ) -> Option<f32> {
        let row_height = crate::app::view::text_util::row_height(12.0);
        // The page drives this column: the line under the top of the column comes to the top here,
        // and that line is marked, so both sides show the same text in the same place.
        let edge = ui.cursor().min.y;
        let (anchor, band) = match (view.editor.as_deref(), view.side.as_deref()) {
            (Some(editor), Some(side)) => self.follow_row(editor, edge, side.offset, row_height),
            _ => (None, Vec::new()),
        };
        // The page walks, the column is put at the line it reached. Not only when the line changes:
        // the page's top lands between rows, so the column has to keep moving with it or the two
        // surfaces drift apart by up to a row. After the move the column sits exactly where the
        // page put it, which is what the next frame reads as "the page is still driving".
        if let Some(row) = anchor {
            self.compare_follow_row = Some(row);
            let want = row as f32 * row_height;
            if let Some(side) = view.side.as_deref_mut()
                && (side.offset - want).abs() > 0.5
            {
                side.offset = want;
            }
            self.compare_follow_offset = Some(want);
        }
        let moved = crate::configure::compare_column::column(ui, view, width, &band, true)?;
        // The column went somewhere the page did not put it: the reader did. Take the line at the
        // top of the column to the top of the page, so the picture of what he reached is in front
        // of him. The follow row is pinned to it first, so the page's own pass next frame sees the
        // two agreeing and writes nothing back.
        let editor = view.editor.as_deref()?;
        let rows = editor.line_count().saturating_sub(1);
        let row = ((moved / row_height).round().max(0.0) as usize).min(rows);
        self.compare_follow_row = Some(row);
        // The column is now where the reader put it, not where the page had it: the next frame
        // must not read this as the page's own doing.
        self.compare_follow_offset = Some(moved);
        let at = editor.index_of(row, 0);
        self.nav.offset_of_byte(self.page.rects(), at)
    }

    /// The source row the page's top edge is over, and that row's bytes, as the one mark to show.
    ///
    /// `(None, [])` when the page has not drawn anything yet (the first frame), which leaves the
    /// column where it was instead of jumping to the top. When `offset` is not where the page last
    /// put the column, the reader scrolled it himself and the page is left alone.
    fn follow_row(
        &self, editor: &crate::app::edit::doc::Doc, edge: f32, offset: f32, row_height: f32,
    ) -> (Option<usize>, Vec<(usize, usize)>) {
        // A row whose height does not match the page's air would make this comparison drift frame
        // after frame; half a row is the tolerance the reader's own wheel could not hide in.
        let expected = self.compare_follow_offset;
        if expected.is_some_and(|expected| (offset - expected).abs() > row_height * 0.5) {
            // The column is not where the page put it: the reader moved it.
            return (None, Vec::new());
        }
        for drawn in self.page.rects() {
            if drawn.rect.bottom() <= edge {
                continue;
            }
            let at = drawn.run.source.start.min(editor.len());
            let row = editor.line_col(at).0;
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
