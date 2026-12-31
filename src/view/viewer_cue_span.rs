//! Putting a character span on one visual line of the page.
//!
//! The rows, the selection and these cues all have to measure the same chunk of the same row.
//! This is that one measurement: wrapped chunks, a folded row's visual line, a long row drawn
//! from part-way in, and the three direction layouts the rows use.

use egui::{FontId, Ui};

use super::viewer_hit::Canvas;
use crate::doc_model::doc::Doc;

/// The part of one row a visual line paints.
pub(crate) struct RowText {
    pub(crate) text: String,
    /// Character columns of `text` this visual line shows.
    pub(crate) window: (usize, usize),
    /// The row's first character column in `text`: zero unless a long row starts part-way in.
    pub(crate) base: usize,
    pub(crate) base_px: f32,
    pub(crate) chunk: usize,
}

/// Read the row window the row painter uses for this visual line.
pub(crate) fn row_text(
    doc: &Doc, canvas: &Canvas, row: usize, chunk: usize, wrap: Option<&super::wrap_map::WrapMap>,
) -> RowText {
    let (base, base_byte, base_px) = match canvas.long {
        Some((long_row, chars, bytes, px)) if long_row == row => (chars, bytes, px),
        _ => (0, 0, 0.0),
    };
    // The painter shapes only what the screen can hold. Reading the same window keeps a cue
    // from measuring characters the row does not draw.
    let gutter = canvas.gutter - canvas.clip.left();
    let room = super::viewer_xscroll::window_chars(
        canvas.clip.width(),
        canvas.x_offset,
        base_px,
        gutter,
        wrap.is_some(),
        canvas.font_size,
    );
    let cap = if wrap.is_some() { room } else { room.max(32 * 1024) };
    let text =
        if base == 0 { doc.line_prefix(row, cap) } else { doc.row_chunk(row, base_byte, room).0 };
    // Cues sit above the very cells the painter shapes: ask the shared layout, not wrap again.
    let metrics = wrap
        .map(|map| map.metrics())
        .unwrap_or_else(|| super::wrap::Metrics::estimate(canvas.font_size));
    let cells = super::visual_row::VisualLayout::new(doc, wrap, metrics, cap).cells(&text, chunk);
    let window = (cells.first.get(), cells.end.get());
    RowText { text, window, base, base_px, chunk }
}

fn prefix_width(ui: &Ui, text: &str, from: usize, to: usize, font: &FontId) -> f32 {
    if to <= from {
        return 0.0;
    }
    let slice: String = text.chars().skip(from).take(to - from).collect();
    super::viewer_metrics::width(ui, &slice, font)
}

/// Screen x range of the characters `lo..hi` of this visual line.
///
/// `lo` and `hi` are local character columns (from `RowText::base`) already clipped to the
/// line's window. `lo == hi` is the single column a guide is drawn in.
pub(crate) fn columns_x(
    ui: &Ui, font: &FontId, canvas: &Canvas, row: &RowText, lo: usize, hi: usize,
) -> (f32, f32) {
    let (window, text) = (row.window, row.text.as_str());
    let left = canvas.gutter + row.base_px - canvas.x_offset;
    let mixed = row.chunk == 0
        && !super::viewer_rtl::pure(text)
        && super::viewer_mixed::visual(text).is_some();
    if super::viewer_rtl::pure(text) {
        // A right-to-left row hangs off the right edge and is mirrored: measure from that edge.
        let right = canvas.clip.max.x - super::viewer_rtl::EDGE_MARGIN;
        let lo_w = prefix_width(ui, text, window.0, lo, font);
        let hi_w = prefix_width(ui, text, window.0, hi, font);
        return (right - hi_w, right - lo_w);
    }
    let Some(mixed_row) = mixed.then(|| super::viewer_mixed::visual(text)).flatten() else {
        let x1 = left + prefix_width(ui, text, window.0, lo, font);
        let x2 = left + prefix_width(ui, text, window.0, hi, font);
        return (x1.min(x2), x1.max(x2));
    };
    let width_to = |column: usize| -> f32 {
        super::viewer_metrics::offset(
            ui,
            &mixed_row.text,
            font,
            super::viewer_mixed::visual_prefix(text, column).unwrap_or(column),
        )
    };
    let right = canvas.clip.max.x - super::viewer_rtl::EDGE_MARGIN;
    let width =
        super::viewer_metrics::offset(ui, &mixed_row.text, font, mixed_row.text.chars().count());
    let delta = super::viewer_mixed::shift(text, left, right, width);
    let x1 = left + width_to(lo) + delta;
    let x2 = left + width_to(hi) + delta;
    (x1.min(x2), x1.max(x2))
}
