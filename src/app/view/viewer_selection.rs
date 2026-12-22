//! Painting a selection: a band behind exactly the characters that are selected.
//!
//! A row is not the unit of a selection — a character is. The band therefore runs from the first
//! selected character's x to the last one's, which is why a few characters selected in the middle
//! of a long row show as a few characters, not as the whole row. A newline counts as selected
//! when its row is inside the range, so the band reaches the right edge there, the way every
//! other editor shows it.

use egui::{Color32, FontId, Painter, Rect, pos2};

use super::doc::Doc;
use super::viewer_hit::Canvas;

/// How many characters of a row a selection band will measure.
///
/// A band only ever spans what is on screen, so a row longer than this cannot show more either.
const COLUMN_CAP: usize = 20_000;

/// Where a selection falls inside one visual line's character window.
///
/// Both arguments are `(first, last)` character columns, half-open. `None` means the window and
/// the selection do not overlap, so there is nothing to paint on this line.
pub(crate) fn span(selected: (usize, usize), window: (usize, usize)) -> Option<(usize, usize)> {
    let start = selected.0.max(window.0);
    let end = selected.1.min(window.1);
    (end > start).then_some((start, end))
}

/// Paint every visible band of the current selection.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw(
    ui: &egui::Ui, painter: &Painter, doc: &Doc, canvas: &Canvas,
    settings: &super::viewer_settings::ViewSettings<'_>, font: &FontId,
    first: super::coords::Visual, last: super::coords::Visual,
) {
    // A surface with no cursor of its own has no selection of its own either. The one selection
    // belongs to the page; a column beside it that read the same shared range painted that range
    // onto its own bytes, which is why the first line of every source column looked selected when
    // nothing had been selected there.
    if !settings.caret {
        return;
    }
    // The one selection: in helix mode it comes from the translator's range, and only the plain
    // editor (which has no translator) falls back to the buffer's own. Reading the buffer's mirror
    // here is what let the band and the block come from two places.
    let primary = match super::helix_state::selection(ui.ctx()) {
        Some(sel) => (sel.primary.from(), sel.primary.to()),
        None => match doc.selection() {
            Some(found) => found,
            None => return,
        },
    };
    let map = settings.mapping();
    let colour = settings.palette.selection;
    bands(ui, painter, doc, canvas, map, font, first, last, &[primary], colour);
    draw_others(ui, painter, doc, canvas, settings, font, first, last);
}

/// Paint the bands of the selections `C` and `s` added, dimmer than the primary one.
///
/// hx paints every selection the same way; this port keeps the primary in [`Doc`] and the rest in
/// `Helix::others`, and drawing only the primary made a multi-cursor look like a single cursor
/// that happened to move twice.
/// Paint the bands of the selections `C` and `s` added, a shade dimmer than the primary one.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_others(
    ui: &egui::Ui, painter: &Painter, doc: &Doc, canvas: &Canvas,
    settings: &super::viewer_settings::ViewSettings<'_>, font: &FontId,
    first: super::coords::Visual, last: super::coords::Visual,
) {
    // The extras come from the same one selection the primary does, never from the buffer mirror.
    let ranges: Vec<(usize, usize)> = super::helix_state::selection(ui.ctx())
        .map(|sel| sel.others_as_pairs())
        .unwrap_or_default()
        .into_iter()
        .filter(|(from, to)| to > from)
        .collect();
    if ranges.is_empty() {
        return;
    }
    bands(
        ui,
        painter,
        doc,
        canvas,
        settings.mapping(),
        font,
        first,
        last,
        &ranges,
        settings.palette.selection.gamma_multiply(0.6),
    );
}

#[allow(clippy::too_many_arguments)]
fn bands(
    ui: &egui::Ui, painter: &Painter, doc: &Doc, canvas: &Canvas, map: super::mapping::Mapping<'_>,
    font: &FontId, first: super::coords::Visual, last: super::coords::Visual,
    ranges: &[(usize, usize)], colour: Color32,
) {
    for (from, to) in ranges.iter().copied() {
        bands_one(ui, painter, doc, canvas, map, font, first, last, (from, to), colour);
    }
}

#[allow(clippy::too_many_arguments)]
fn bands_one(
    ui: &egui::Ui, painter: &Painter, doc: &Doc, canvas: &Canvas, map: super::mapping::Mapping<'_>,
    font: &FontId, first: super::coords::Visual, last: super::coords::Visual,
    (from, to): (usize, usize), colour: Color32,
) {
    let (start_row, start_column) = doc.line_col(from);
    let (end_row, end_column) = doc.line_col(to);
    let last_visible = canvas.clip.right() - 4.0;
    let (first, last) = (first.get(), last.get());

    for visual in first..last {
        let (row_index, chunk) = map.resolve(super::coords::Visual::of(visual));
        let row = row_index.get();
        if row < start_row || row > end_row {
            continue;
        }
        // A prefix, never the row: on a file that is one 500 MB line this copied half a
        // gigabyte and counted 500 million characters on every frame of a drag.
        let text = doc.line_prefix(row, COLUMN_CAP);
        let measured = text.chars().count();
        // Past the cap the row is "longer than anything visible"; the sentinel keeps the
        // comparisons below meaning "there is more text here", without counting it.
        let columns = if measured >= COLUMN_CAP { usize::MAX / 4 } else { measured };
        // The same cells the painter shapes: only the open-ended sentinel stays local to this
        // painter, where it keeps a band reaching past the end of the measured prefix.
        let wrap = map.wrap();
        let metrics = wrap
            .map(|wrap| wrap.metrics())
            .unwrap_or_else(|| super::wrap::Metrics::estimate(font.size));
        let cells = super::visual_row::VisualLayout::new(doc, wrap, metrics, COLUMN_CAP)
            .cells(&text, chunk);
        let window = visible_window(&cells, columns);
        let selected = (
            if row == start_row { start_column } else { 0 },
            if row == end_row { end_column } else { columns },
        );
        let Some((lo, hi)) = span(selected, window) else {
            continue;
        };
        // A row that is selected past its own end owns the newline, so the band goes to the edge.
        let to_edge = hi >= columns && (row < end_row || hi >= window.1 && window.1 < columns);
        // A right-to-left row is drawn mirrored against the right edge, so its band is measured
        // from that edge too and runs the other way.
        // A row that mixes directions is drawn in visual order: the band's edges are measured
        // against that order, not by counting logical characters.
        let mixed = super::viewer_mixed::visual(&text);
        let width_to = |column: usize| -> f32 {
            match &mixed {
                Some(row) => super::viewer_metrics::offset(
                    ui,
                    &row.text,
                    font,
                    super::viewer_mixed::visual_prefix(&text, column).unwrap_or(column),
                ),
                None => prefix_width(ui, &text, window.0, column, font),
            }
        };
        let (x1, x2) = if super::viewer_rtl::pure(&text) {
            let right = canvas.clip.max.x - super::viewer_rtl::EDGE_MARGIN;
            let lo_w = prefix_width(ui, &text, window.0, lo, font);
            let hi_w = if to_edge {
                prefix_width(ui, &text, window.0, columns.min(text.chars().count()), font)
            } else {
                prefix_width(ui, &text, window.0, hi, font)
            };
            (right - hi_w, right - lo_w)
        } else {
            // A mixed row whose paragraph runs right to left hangs off the right edge; the band
            // moves with the row rather than being measured from the gutter.
            let left = canvas.gutter - canvas.x_offset;
            let delta = match &mixed {
                Some(row) => {
                    let right = canvas.clip.max.x - super::viewer_rtl::EDGE_MARGIN;
                    let width = super::viewer_metrics::offset(
                        ui,
                        &row.text,
                        font,
                        row.text.chars().count(),
                    );
                    super::viewer_mixed::shift(&text, left, right, width)
                }
                None => 0.0,
            };
            let x1 = left + width_to(lo) + delta;
            let x2 = if to_edge { last_visible } else { left + width_to(hi) + delta };
            (x1, x2)
        };
        if x2 <= x1 {
            continue;
        }
        let y = canvas.row_y(super::coords::Visual::of(visual));
        painter.rect_filled(
            Rect::from_min_max(pos2(x1, y), pos2(x2, y + canvas.row_h)),
            0.0,
            colour,
        );
    }
}

/// Turn shared cells into this painter's half-open window, keeping its open-ended sentinel.
fn visible_window(cells: &super::visual_row::RowCells, columns: usize) -> (usize, usize) {
    let end = if columns == usize::MAX / 4 && cells.tail { columns } else { cells.end.get() };
    (cells.first.get(), end)
}

/// Width of the characters between two columns of one row.
fn prefix_width(ui: &egui::Ui, text: &str, from: usize, to: usize, font: &FontId) -> f32 {
    if to <= from {
        return 0.0;
    }
    let slice: String = text.chars().skip(from).take(to - from).collect();
    super::viewer_metrics::width(ui, &slice, font)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_selection_inside_a_window_is_the_selection() {
        assert_eq!(span((10, 20), (0, 100)), Some((10, 20)));
    }

    #[test]
    fn a_selection_before_the_window_is_nothing() {
        assert_eq!(span((10, 20), (30, 60)), None);
    }

    #[test]
    fn a_selection_covering_the_window_is_the_whole_window() {
        assert_eq!(span((10, 200), (30, 60)), Some((30, 60)));
    }

    #[test]
    fn a_window_past_the_selection_end_stops_at_the_selection() {
        assert_eq!(span((10, 40), (30, 60)), Some((30, 40)));
    }

    #[test]
    fn an_empty_selection_paints_nothing() {
        assert_eq!(span((10, 10), (0, 100)), None);
    }

    #[test]
    fn the_window_edges_are_half_open() {
        // A window that ends exactly where the selection starts does not overlap it.
        assert_eq!(span((20, 30), (0, 20)), None);
        assert_eq!(span((20, 30), (30, 40)), None);
        assert_eq!(span((20, 30), (19, 21)), Some((20, 21)));
    }

    #[test]
    fn an_unwrapped_row_cut_by_the_cap_keeps_its_open_end() {
        let metrics = super::super::wrap::Metrics::estimate(13.0);
        let cells = super::super::visual_row::RowCells::at("abcd", 0, None, metrics, 2);
        assert_eq!(visible_window(&cells, usize::MAX / 4), (0, usize::MAX / 4));
        assert_eq!(visible_window(&cells, 20), (0, 2));
    }
}
