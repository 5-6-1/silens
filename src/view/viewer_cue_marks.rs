//! Cues that belong to character ranges: indentation guides, search hits, and the IME underline.
//!
//! Every one reads its rows, chunks and visual lines from the mapping the text was painted with.
//! A cue that forms a second opinion from raw row numbers drifts as soon as wrap or folding is on.

use egui::{Color32, FontId, Painter, Rect, Stroke, Ui, pos2, vec2};

use super::viewer_cue_span::{columns_x, row_text};
use super::viewer_hit::Canvas;
use super::viewer_settings::ViewSettings;
use super::visual_row::VisualLayout;
use crate::doc_model::doc::Doc;
use crate::geometry::coords::{Column, Row, Visual};
use crate::theme;

/// `(visual, row, chunk)` for every visual line on the page, once per frame.
fn visible(
    layout: &VisualLayout, map: super::mapping::Mapping<'_>, first: Visual, last: Visual,
) -> Vec<(usize, usize, usize)> {
    layout
        .places(map, first, last)
        .map(|place| (place.visual.get(), place.row.get(), place.chunk))
        .collect()
}

/// The layout used to ask where a visual line sits and which row a document position lands on.
pub(crate) fn make_layout(
    doc: &Doc, map: super::mapping::Mapping<'_>, font_size: f32,
) -> VisualLayout {
    let wrap = map.wrap();
    let metrics = wrap
        .map(|wrap| wrap.metrics())
        .unwrap_or_else(|| super::wrap::Metrics::estimate(font_size));
    VisualLayout::new(doc, wrap, metrics, usize::MAX)
}

/// One hairline per indent level, in the blank columns of the visual line that shows them.
#[allow(clippy::too_many_arguments)]
pub(crate) fn indent_guides(
    ui: &Ui, painter: &Painter, doc: &Doc, canvas: &Canvas, font: &FontId, first: Visual,
    last: Visual, settings: &ViewSettings<'_>,
) {
    let map = settings.mapping();
    let guide = theme::guide();
    let layout = make_layout(doc, map, settings.font_size);
    let entries = visible(&layout, map, first, last);
    for (visual, row, chunk) in entries {
        // Indentation is at the front of a row: 64 characters settle it, however long the row is.
        let text = doc.line_prefix(row, 64);
        let spaces = text.chars().take_while(|character| *character == ' ').count();
        let depth = spaces / 4;
        if depth == 0 {
            continue;
        }
        let line = row_text(doc, canvas, row, chunk, map.wrap());
        for level in 1..=depth {
            let column = level * 4;
            // The same mapping the caret uses: a guide belongs to the chunk that shows its column.
            if layout.visual_of_doc(map, doc, Row::of(row), Column::of(column)).get() != visual {
                continue;
            }
            let from = line.base + line.window.0;
            let to = line.base + line.window.1;
            if column < from || column > to {
                continue;
            }
            let local = column - line.base;
            let (x, _) = columns_x(ui, font, canvas, &line, local, local);
            let top = canvas.row_y(Visual::of(visual));
            painter.vline(x, top..=top + canvas.row_h, Stroke::new(1.0, guide));
        }
    }
}

/// A band behind every visible search hit; the current one uses the selection colour.
pub(crate) fn draw_matches(
    ui: &Ui, painter: &Painter, doc: &Doc, canvas: &Canvas, settings: &ViewSettings<'_>,
    first: Visual, last: Visual,
) {
    if settings.matches.is_empty() || last <= first {
        return;
    }
    let map = settings.mapping();
    let layout = make_layout(doc, map, settings.font_size);
    let entries = visible(&layout, map, first, last);
    let font = &settings.font;
    let advance = super::viewer_metrics::width(ui, " ", font).max(1.0);
    let palette = crate::theme::active();
    for (index, (start, end)) in settings.matches.iter().copied().enumerate() {
        if end <= start {
            continue;
        }
        let (start_row, start_column) = doc.line_col(start);
        let last_byte = doc.prev_char(end);
        let (end_row, end_column) = doc.line_col(last_byte);
        let colour = if index == settings.current_match {
            palette.find_current()
        } else {
            palette.find_hit()
        };
        let from = entries.partition_point(|&(_, row, _)| row < start_row);
        for &(visual, row, chunk) in &entries[from..] {
            if row > end_row {
                break;
            }
            let line = row_text(doc, canvas, row, chunk, map.wrap());
            let shown = (line.base + line.window.0, line.base + line.window.1);
            let wanted = (
                if row == start_row { start_column } else { 0 },
                if row == end_row { end_column.saturating_add(1) } else { usize::MAX / 4 },
            );
            let lo = wanted.0.max(shown.0);
            let hi = wanted.1.min(shown.1);
            if hi <= lo {
                continue;
            }
            let (x1, x2) = columns_x(ui, font, canvas, &line, lo - line.base, hi - line.base);
            if x2 <= x1 {
                continue;
            }
            let y = canvas.row_y(Visual::of(visual));
            let width = (x2 - x1).max(advance);
            painter.rect_filled(
                Rect::from_min_size(pos2(x1, y), vec2(width, canvas.row_h)),
                2.0,
                colour,
            );
        }
    }
}

/// One underline for the IME composition, split across the visual lines and rows that show it.
#[allow(clippy::too_many_arguments)]
pub(crate) fn composition_underline(
    ui: &Ui, painter: &Painter, doc: &Doc, canvas: &Canvas, font: &FontId,
    settings: &ViewSettings<'_>, first: Visual, last: Visual, accent: Color32,
) {
    let Some((from, to)) = doc.composition() else {
        return;
    };
    if to <= from || last <= first {
        return;
    }
    let (start_row, start_column) = doc.line_col(from);
    let last_byte = doc.prev_char(to);
    let (end_row, end_column) = doc.line_col(last_byte);
    let map = settings.mapping();
    let layout = make_layout(doc, map, settings.font_size);
    for (visual, row, chunk) in visible(&layout, map, first, last) {
        if row < start_row || row > end_row {
            continue;
        }
        let line = row_text(doc, canvas, row, chunk, map.wrap());
        let shown = (line.base + line.window.0, line.base + line.window.1);
        let wanted = (
            if row == start_row { start_column } else { 0 },
            if row == end_row { end_column.saturating_add(1) } else { usize::MAX / 4 },
        );
        let lo = wanted.0.max(shown.0);
        let hi = wanted.1.min(shown.1);
        if hi <= lo {
            continue;
        }
        let (x1, x2) = columns_x(ui, font, canvas, &line, lo - line.base, hi - line.base);
        if x2 <= x1 {
            continue;
        }
        let y = canvas.row_y(Visual::of(visual)) + canvas.row_h - 1.5;
        painter.line_segment([pos2(x1, y), pos2(x2, y)], Stroke::new(1.0, accent));
    }
}
