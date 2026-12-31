//! Cues painted behind the text (the current-line band) and the caret's horizontal placement.
//!
//! They take the same canvas the rows are drawn with, so they cannot drift from the text.

use egui::{Painter, Rect, pos2};

use crate::doc_model::doc::Doc;
use crate::theme;

use super::mapping::Mapping;
use super::viewer_hit::Canvas;
use super::wrap_map::WrapMap;

/// What the caret cues need from a frame's view settings.
pub(crate) trait CueSettings {
    fn caret(&self) -> bool;
    fn caret_at(&self, ctx: &egui::Context, doc: &Doc) -> usize;
    fn mapping(&self) -> Mapping<'_>;
    fn wrap(&self) -> Option<&WrapMap>;
}

/// Most characters measured to place the caret in one frame. A screen holds a few hundred; a
/// caret a hundred million columns away is placed by its monospace advance instead, and the step
/// table catches up until the exact answer is a small window again.
const PLACE_CAP: usize = 4_096;

/// One character's advance in the reader's own font.
///
/// It used to be `size * 0.6`, the monospace table: at a hundred million columns the caret and
/// the bands then snapped to a grid the drawn glyphs do not have.
fn canvas_advance(ui: &egui::Ui, font: &egui::FontId) -> f32 {
    super::viewer_metrics::width(ui, "0", font).max(1.0)
}

/// A soft band behind the caret's row.
pub(crate) fn line_band(painter: &Painter, canvas: &Canvas, line: crate::geometry::coords::Visual) {
    let y = canvas.row_y(line);
    painter.rect_filled(
        Rect::from_min_max(
            pos2(canvas.clip.left(), y),
            pos2(canvas.clip.right(), y + canvas.row_h),
        ),
        0.0,
        theme::line_band(),
    );
}

/// The band behind the caret's row, when the caret's row is one of the lines on the page.
pub(crate) fn caret_band(
    ui: &egui::Ui, painter: &Painter, canvas: &Canvas, settings: &(impl CueSettings + ?Sized),
    doc: &Doc, page: (crate::geometry::coords::Visual, crate::geometry::coords::Visual),
) {
    if !settings.caret() {
        return;
    }
    let (row, column) = doc.line_col(settings.caret_at(ui.ctx(), doc));
    let visual = settings.mapping().visual_of_doc(
        doc,
        crate::geometry::coords::Row::of(row),
        crate::geometry::coords::Column::of(column),
    );
    if visual >= page.0 && visual < page.1 {
        line_band(painter, canvas, visual);
    }
}

/// Where a row's text begins on screen, and how far the page has scrolled sideways.
///
/// Both numbers are needed by every horizontal measurement, and passing them as one value keeps
/// the call readable at the two places that ask where a cell is.
#[derive(Clone, Copy)]
pub(crate) struct Origin {
    pub(crate) gutter: f32,
    pub(crate) x_offset: f32,
}

/// Screen x of the cell at `at`.
///
/// The caller names the cell, not the document's caret: for a range the two differ (hx's
/// `Range::cursor` is the last covered character for a forward range and the head for a reverse
/// one), and asking the document's own caret put the block one cell past the glyph it covers.
///
/// A wrapped row is drawn in chunks, so the x is measured from the start of the caret's own
/// chunk; measuring from the row's beginning put a caret on the second visual line far right.
pub(crate) fn caret_x(
    ui: &egui::Ui, doc: &Doc, at: usize, settings: &(impl CueSettings + ?Sized),
    long: Option<(usize, usize, usize, f32)>, origin: Origin, font: &egui::FontId,
) -> f32 {
    let Origin { gutter, x_offset } = origin;
    let (line, column) = doc.line_col(at);
    let (base, base_byte, base_px) = match long {
        Some((long_row, chars, bytes, px)) if long_row == line => (chars, bytes, px),
        _ => (0, 0, 0.0),
    };
    let column_in = column.saturating_sub(base);
    if column < base {
        // The caret is left of what is drawn: ask for a screen's worth, and `reveal` scrolls
        // back until the caret is in view.
        return gutter - x_offset - 32.0;
    }
    if column_in > PLACE_CAP {
        // Far past what is drawn: the rows are monospace, so the advance is the whole answer,
        // and asking for a hundred million characters would copy the row every frame.
        return gutter + base_px - x_offset + column_in as f32 * canvas_advance(ui, font);
    }
    let line_text = if base == 0 {
        doc.line_prefix(line, column.saturating_add(1))
    } else {
        doc.row_chunk(line, base_byte, column_in.saturating_add(1)).0
    };
    // A caret on a plain wrapped row measures from the start of the shared layout's chunk.
    let chunk_start = if base == 0 {
        settings
            .wrap()
            .map(|map| {
                let layout =
                    super::visual_row::VisualLayout::new(doc, Some(map), map.metrics(), usize::MAX);
                layout.chunk_at(&line_text, column).1.first.get()
            })
            .unwrap_or(0)
    } else {
        0
    };
    // The drawn glyphs decide, not a sum of advances: egui rounds every glyph's position, so a
    // prefix's total width drifts from where its last glyph lands and the block sat beside the
    // character instead of on it. `offset` reads the same galley the row is painted from.
    // A row that mixes directions draws its characters in visual order, so the caret asks where
    // the logical column lands there instead of counting characters.
    let (drawn, within) = match super::viewer_mixed::visual_prefix(&line_text, column_in) {
        Some(prefix) => (
            super::viewer_mixed::visual(&line_text).map(|row| row.text).unwrap_or_default(),
            prefix,
        ),
        None => (
            line_text.chars().skip(chunk_start).take(column_in - chunk_start + 1).collect(),
            column_in - chunk_start,
        ),
    };
    let start = gutter + base_px - x_offset;
    let x = start + super::viewer_metrics::offset(ui, &drawn, font, within);
    // A mixed row whose paragraph runs right to left is painted from the right edge, so the
    // caret moves with it.
    let x = if super::viewer_rtl::pure(&line_text) {
        x
    } else if let Some(row) = super::viewer_mixed::visual(&line_text) {
        let width = super::viewer_metrics::offset(ui, &row.text, font, row.text.chars().count());
        x + super::viewer_mixed::shift(
            &line_text,
            start,
            ui.clip_rect().max.x - super::viewer_rtl::EDGE_MARGIN,
            width,
        )
    } else {
        x
    };
    if super::viewer_rtl::pure(&line_text) {
        // The row hangs off the right edge with its glyphs mirrored, so a caret this far into
        // the row sits at the same distance back from that edge.
        let right = ui.clip_rect().max.x - super::viewer_rtl::EDGE_MARGIN;
        return right - (x - start);
    }
    x
}
