//! Cues painted behind and over the text: the current-line band, indentation guides, and
//! the bracket-pair box.
//!
//! They take the same canvas the rows are drawn with, so they cannot drift from the text.

use egui::{Color32, Painter, Rect, Stroke, pos2, vec2};

use super::doc::Doc;
use super::text_util::bracket_pair;
use super::viewer::ViewSettings;
use super::viewer_input::Canvas;
use crate::theme;

/// How far past the caret a matching bracket is looked for. A row can be a megabyte long, so
/// the hunt is bounded: a pair further apart than this simply is not tinted.
const REACH: usize = 4_096;

/// A soft band behind the caret's row.
pub(crate) fn line_band(painter: &Painter, canvas: &Canvas, line: usize) {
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

/// One hairline per indent level, drawn in the blank columns so no glyph is covered.
pub(crate) fn indent_guides(
    painter: &Painter, doc: &Doc, canvas: &Canvas, first: usize, last: usize,
) {
    let guide = theme::guide();
    let advance = canvas.font_size * 0.6;
    // A row can be a megabyte long, and this runs for every visible row every frame; the
    // indentation is at the front, so 64 characters settle it.
    for line in first..last {
        let text = doc.line_prefix(line, 64);
        let spaces = text.chars().take_while(|character| *character == ' ').count();
        let depth = spaces / 4;
        if depth == 0 {
            continue;
        }
        let top = canvas.row_y(line);
        for level in 1..=depth {
            let x = canvas.gutter + level as f32 * 4.0 * advance;
            painter.vline(x, top..=top + canvas.row_h, Stroke::new(1.0, guide));
        }
    }
}

/// Tint the bracket pair around the caret, when both ends are on visible rows.
///
/// A tint, not an outline: an outlined cell reads as a stray empty text box sitting in the
/// line (that is exactly how a reader described it), while a soft fill reads as "these two
/// belong together", which is what other editors do.
pub(crate) fn bracket_box(
    painter: &Painter, doc: &Doc, canvas: &Canvas, first: usize, last: usize,
) {
    let (caret_line, caret_column) = doc.line_col(doc.caret());
    // Only the caret's neighbourhood matters, and a minified row can be hundreds of megabytes;
    // reading the whole row here hung the window on such a file.
    let line = doc.line_prefix(caret_line, caret_column.saturating_add(REACH));
    if line.chars().count() <= caret_column {
        return;
    }
    let caret_byte = line.char_indices().nth(caret_column).map_or(line.len(), |(offset, _)| offset);
    let Some(matched) = bracket_pair(&line, caret_byte) else {
        return;
    };
    let advance = canvas.font_size * 0.6;
    for position in [matched.0, matched.1] {
        let column = line[..position].chars().count();
        if caret_line < first || caret_line >= last {
            continue;
        }
        let x = canvas.gutter + column as f32 * advance;
        let y = canvas.row_y(caret_line);
        let accent = theme::accent();
        let tint = Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 44);
        painter.rect_filled(
            Rect::from_min_size(pos2(x - 1.0, y), vec2(advance + 2.0, canvas.row_h)),
            2.0,
            tint,
        );
    }
}

/// A band behind every visible search hit; the current one is drawn warmer.
pub(crate) fn draw_matches(
    ui: &egui::Ui, painter: &egui::Painter, doc: &Doc, canvas: &super::viewer_input::Canvas,
    settings: &ViewSettings<'_>, first: usize, last: usize,
) {
    if settings.matches.is_empty() {
        return;
    }
    // Only the byte window covered by the visible rows, so an 80 MB file with 20 000
    // hits costs nothing per frame.
    // `first`/`last` are visual lines when wrap is on; the byte window has to be built from
    // the *rows* they belong to, or every hit on a wrapped row is filtered out before it is
    // painted — which is why a search found hits it never showed.
    let (first_row, last_row) = match settings.wrap() {
        Some(map) => (map.resolve(first).0, map.resolve(last.saturating_sub(1)).0),
        None => (first, last.saturating_sub(1)),
    };
    let font_id = egui::FontId::monospace(settings.font_size);
    let advance = settings.font_size * 0.6;

    for (index, (start, end)) in settings.matches.iter().enumerate() {
        let (line, column) = doc.line_col(doc.char_of_byte(*start));
        // The visible rows decide what is painted. A byte window was meant to save work on a
        // file with thousands of hits, but it was a second opinion about the same fact — and it
        // disagreed: every hit was rejected as "past the window" and no band ever appeared.
        if line < first_row || line > last_row {
            continue;
        }
        let hit_chars = doc.char_of_byte(*end).saturating_sub(doc.char_of_byte(*start));
        // Enough of the row to place this hit, and no more: the row may be a megabyte long.
        let line_text = doc.line_prefix(line, column.saturating_add(hit_chars).saturating_add(64));
        // With wrap on, a match sits on its row's visual line, and its x starts at the
        // beginning of that chunk: measuring from the row's start put every hit far right of
        // the text, which is what made the hits look like they were somewhere else.
        let (visual, chunk_start, chunk_end) = match settings.wrap() {
            Some(map) => {
                let (chunk, start) = map.chunk_of(column, &line_text);
                let starts = super::wrap::chunk_starts(&line_text, map.usable(), map.metrics());
                let end = starts.get(chunk + 1).copied().unwrap_or(line_text.chars().count());
                (map.first_visual(line) + chunk, start, end)
            }
            None => (line, 0, line_text.chars().count()),
        };
        if visual < first || visual >= last {
            continue;
        }
        // A hit entirely right of this chunk belongs to the next one.
        if column >= chunk_end && chunk_end > chunk_start {
            continue;
        }
        let shown = hit_chars.min(chunk_end.saturating_sub(column));
        if shown == 0 {
            continue;
        }
        let hit: String = line_text.chars().skip(column).take(shown).collect();
        let width = super::viewer_metrics::width(ui, &hit, &font_id);
        let prefix: String =
            line_text.chars().skip(chunk_start).take(column - chunk_start).collect();
        let x =
            canvas.gutter - canvas.x_offset + super::viewer_metrics::width(ui, &prefix, &font_id);
        let y = canvas.row_y(visual);
        // The same family as the selection: a hit is a softened selection, the current hit is
        // the selection itself. Painting them in two unrelated colours is what made the search
        // band look pasted on.
        let palette = crate::theme::active();
        let colour = if index == settings.current_match {
            palette.find_current()
        } else {
            palette.find_hit()
        };
        painter.rect_filled(
            Rect::from_min_size(pos2(x, y), vec2(width.max(advance), canvas.row_h)),
            2.0,
            colour,
        );
    }
}

/// The IME composition is text like any other: it needs the underline that shows what is being
/// composed, drawn where the composition starts and as wide as its text.
pub(crate) fn composition_underline(
    ui: &egui::Ui, painter: &Painter, doc: &Doc, canvas: &Canvas, font: &egui::FontId,
    span: (usize, usize), accent: egui::Color32,
) {
    let (first, last) = span;
    let Some((from, to)) = doc.composition() else {
        return;
    };
    let (line, column) = doc.line_col(from);
    if line < first || line >= last {
        return;
    }
    // Bounded: the row may be a megabyte long and only the part before the caret is used.
    let before = doc.line_prefix(line, column);
    let composed: String = doc.slice(from, to);
    let x = canvas.gutter - canvas.x_offset + super::viewer_metrics::width(ui, &before, font);
    let width = super::viewer_metrics::width(ui, &composed, font);
    let y = canvas.row_y(line) + canvas.row_h - 1.5;
    painter.line_segment([pos2(x, y), pos2(x + width, y)], Stroke::new(1.0, accent));
}

/// Screen x of the caret.
///
/// A wrapped row is drawn in chunks, so the x is measured from the start of the caret's own
/// chunk; measuring from the row's beginning put a caret on the second visual line far right.
pub(crate) fn caret_x(
    ui: &egui::Ui, doc: &Doc, settings: &ViewSettings<'_>, gutter: f32, x_offset: f32,
    font: &egui::FontId,
) -> f32 {
    let (line, column) = doc.line_col(doc.caret());
    let line_text = doc.line_prefix(line, column.saturating_add(1));
    let chunk_start = match settings.wrap() {
        Some(map) => map.chunk_of(column, &line_text).1,
        None => 0,
    };
    let prefix: String = line_text.chars().skip(chunk_start).take(column - chunk_start).collect();
    gutter - x_offset + super::viewer_metrics::width(ui, &prefix, font)
}
