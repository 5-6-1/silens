//! Cues painted behind and over the text: the current-line band, indentation guides, and
//! the bracket-pair box.
//!
//! They take the same canvas the rows are drawn with, so they cannot drift from the text.

use egui::{Painter, Rect, Stroke, StrokeKind, pos2, vec2};

use super::doc::Doc;
use super::text_util::bracket_pair;
use super::viewer::ViewSettings;
use super::viewer_input::Canvas;
use crate::theme;

/// A soft band behind the caret's row.
pub(crate) fn line_band(painter: &Painter, canvas: &Canvas, line: usize) {
    let y = canvas.screen_top + line as f32 * canvas.row_h - canvas.offset;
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
    for line in first..last {
        let text = doc.line_text(line);
        let spaces = text.chars().take_while(|character| *character == ' ').count();
        let depth = spaces / 4;
        if depth == 0 {
            continue;
        }
        let top = canvas.screen_top + line as f32 * canvas.row_h - canvas.offset;
        for level in 1..=depth {
            let x = canvas.gutter + level as f32 * 4.0 * advance;
            painter.vline(x, top..=top + canvas.row_h, Stroke::new(1.0, guide));
        }
    }
}

/// Outline the bracket pair around the caret, when both ends are on visible rows.
pub(crate) fn bracket_box(
    painter: &Painter, doc: &Doc, canvas: &Canvas, first: usize, last: usize,
) {
    let (caret_line, caret_column) = doc.line_col(doc.caret());
    let line = doc.line_text(caret_line);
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
        let y = canvas.screen_top + caret_line as f32 * canvas.row_h - canvas.offset;
        painter.rect_stroke(
            Rect::from_min_size(pos2(x - 1.0, y), vec2(advance + 2.0, canvas.row_h)),
            2.0,
            Stroke::new(1.0, theme::accent()),
            StrokeKind::Inside,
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
    let from = doc.byte_of_char(doc.index_of(first, 0));
    let to = doc.byte_of_char(doc.index_of(last.saturating_sub(1), 0));
    let font_id = egui::FontId::monospace(settings.font_size);
    let advance = settings.font_size * 0.6;
    for (index, (start, end)) in settings.matches.iter().enumerate() {
        if *end < from || *start > to {
            continue;
        }
        let (line, column) = doc.line_col(doc.char_of_byte(*start));
        if line < first || line >= last {
            continue;
        }
        let hit: String = doc.slice(doc.char_of_byte(*start), doc.char_of_byte(*end));
        let width = super::viewer_metrics::width(ui, &hit, &font_id);
        let prefix: String = doc.line_text(line).chars().take(column).collect();
        let x = canvas.gutter + super::viewer_metrics::width(ui, &prefix, &font_id);
        let y = canvas.screen_top + line as f32 * canvas.row_h - canvas.offset;
        let colour =
            if index == settings.current_match { theme::accent_soft() } else { theme::hover() };
        painter.rect_filled(
            Rect::from_min_size(pos2(x, y), vec2(width.max(advance), canvas.row_h)),
            2.0,
            colour,
        );
    }
}
