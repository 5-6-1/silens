//! The source column beside the rendered page.
//!
//! Split out of `markdown/mod.rs` to keep that file inside the line budget; the drawing itself is
//! the shared [`crate::app::view::companion`] column, which every page configuration will use.

use egui::Ui;

/// The width of the divider the reader drags, in points.
const DIVIDER: f32 = 7.0;

/// The widget id of the source surface: one per tab, so its focus and drag land in one place.
const SOURCE_SURFACE: usize = 1;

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
    /// The column is a text surface of its own: it draws the tab's live buffer with the shared
    /// viewer and takes its own input, so typing here is typing in the file. It keeps its own
    /// scroll and wrap index in the tab's `Pane`, because two surfaces cannot share one offset.
    pub(super) fn source_column(
        &mut self, ui: &mut Ui, view: &mut crate::configure::View<'_>, width: f32,
    ) {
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
        let palette = *view.palette;
        let (Some(editor), Some(side)) = (view.editor.as_deref_mut(), view.side.as_deref_mut())
        else {
            // No buffer (a routed or read-only document): the column still exists, and says so.
            side_ui.label(
                egui::RichText::new("（这份文档没有可编辑的文本）").size(11.5).color(palette.text3),
            );
            self.compare_divider_space(ui);
            return;
        };
        let font = egui::FontId::monospace(12.0);
        // The page drives this column: the line under the page's top edge comes to the top here,
        // and that line is marked, so the two sides always show the same text in the same place.
        // Only on a change, so a reader who scrolls this column keeps his place until the page moves.
        let (anchor, band) = self.follow_row(editor, strip.top());
        if self.compare_follow_row != anchor {
            self.compare_follow_row = anchor;
            if let Some(row) = anchor {
                side.offset = row as f32 * crate::app::view::text_util::row_height(12.0);
            }
        }
        let mut settings = crate::app::viewer_settings::ViewSettings {
            font_size: 12.0,
            font,
            palette: &palette,
            offset: side.offset,
            x_offset: side.x_offset,
            editable: true,
            caret: true,
            highlight: None,
            matches: band.as_slice(),
            current_match: 0,
            rows: &mut side.rows,
            block_enter: false,
            indent: None,
            // The source is read like a file, not reflowed: a long line scrolls sideways, and the
            // columns of the page keep the same line numbers as the bytes.
            wrap_enabled: false,
            wrap_cache: &mut side.wrap_cache,
            wrap_width: &mut side.wrap_width,
            wrap_pin: Some(&mut side.wrap_pin),
            wrap_measured_elsewhere: false,
            folds: Some(&mut side.folds),
            syntax: Some(&mut side.syntax),
            followed: &mut side.followed,
            woken: None,
            row_width: Some(&mut side.row_width),
            brackets: Some(side.brackets.get_or_insert_default()),
            complete: None,
            symbols: &[],
            keywords: "",
        };
        let outcome =
            crate::app::view::viewer::view(&mut side_ui, editor, SOURCE_SURFACE, &mut settings);
        side.offset = outcome.offset;
        side.x_offset = outcome.x_offset;
        if outcome.changed {
            // The page reads its caret and text from the same buffer, so one flag is enough for the
            // shell to know the tab is modified.
            view.edited = true;
        }
        self.compare_divider_space(ui);
    }

    /// The source row the page's top edge is over, and that row's bytes, as the one mark to show.
    ///
    /// `None` when the page has not drawn anything yet (the first frame), which leaves the column
    /// where it was instead of jumping to the top.
    fn follow_row(
        &self, editor: &crate::app::edit::doc::Doc, edge: f32,
    ) -> (Option<usize>, Vec<(usize, usize)>) {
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

    /// The cell the divider sits in: its space is taken here, but it is made draggable after the
    /// page is drawn, because widgets register in order and an earlier one loses every press.
    fn compare_divider_space(&mut self, ui: &mut Ui) {
        let (rect, _) = ui.allocate_exact_size(
            egui::vec2(DIVIDER, ui.available_height().max(400.0)),
            egui::Sense::hover(),
        );
        self.compare_divider = Some(rect);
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
