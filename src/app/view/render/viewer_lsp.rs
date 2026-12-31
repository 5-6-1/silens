//! Language-server marks drawn over the page: diagnostic squiggles and inlay hints.
//!
//! Both use the same visual-line map as the rows and the caret cues, so wrapped, folded and
//! scrolled rows put them on the characters the server named.

use std::collections::BTreeMap;

use egui::{Color32, FontId, Painter, Pos2, Shape, Stroke, Ui, pos2};

use super::coords::Visual;
use super::doc::Doc;
use super::viewer::ViewSettings;
use super::viewer_cue_marks::make_layout;
use super::viewer_hit::Canvas;
use crate::lsp::LspInlayHint;
use crate::view::viewer_cue_span::{RowText, columns_x, row_text};

fn severity_colour(severity: u8, palette: &crate::theme::Palette) -> Color32 {
    match severity {
        1 => palette.error,
        2 => palette.syntax.number,
        3 => palette.link,
        _ => palette.text3,
    }
}

/// Draw wavy underlines for diagnostics and dots beside the rows that carry them.
pub(crate) fn draw_diagnostics(
    ui: &Ui, painter: &Painter, doc: &Doc, canvas: &Canvas, settings: &ViewSettings<'_>,
    first: Visual, last: Visual,
) {
    if settings.diagnostics.is_empty() || last <= first {
        return;
    }
    let map = settings.mapping();
    let layout = make_layout(doc, map, settings.font_size);
    let entries: Vec<(usize, usize, usize)> = layout
        .places(map, first, last)
        .map(|place| (place.visual.get(), place.row.get(), place.chunk))
        .collect();
    let font = &settings.font;
    let advance = super::viewer_metrics::width(ui, " ", font).max(1.0);
    let palette = settings.palette;
    let painter = painter.with_clip_rect(canvas.clip);
    let mut markers: BTreeMap<usize, (usize, u8)> = BTreeMap::new();
    for diagnostic in settings.diagnostics.iter().take(2_000) {
        let start = diagnostic.start_byte.min(doc.len());
        let end = diagnostic.end_byte.clamp(start, doc.len());
        let (start_row, start_column) = doc.line_col(start);
        let last_byte = if end > start { doc.prev_char(end) } else { start };
        let (end_row, end_column) = doc.line_col(last_byte);
        let colour = severity_colour(diagnostic.severity, palette);
        let from = entries.partition_point(|&(_, row, _)| row < start_row);
        for &(visual, row, chunk) in &entries[from..] {
            if row > end_row {
                break;
            }
            if chunk == 0 {
                markers
                    .entry(row)
                    .and_modify(|entry| {
                        if diagnostic.severity < entry.1 {
                            *entry = (visual, diagnostic.severity);
                        }
                    })
                    .or_insert((visual, diagnostic.severity));
            }
            if end == start {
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
            let y = canvas.row_y(Visual::of(visual)) + canvas.row_h - 2.0;
            squiggle(&painter, x1, x2.max(x1 + advance), y, colour);
        }
    }
    for (_, (visual, severity)) in markers {
        let colour = severity_colour(severity, palette);
        let y = canvas.row_y(Visual::of(visual)) + canvas.row_h * 0.5;
        painter.circle_filled(pos2(canvas.clip.left() + 4.0, y), 2.4, colour);
    }
}

/// Draw every language-server decoration over the rows: diagnostics first, then annotations.
pub(crate) fn draw_overlays(
    ui: &egui::Ui, painter: &egui::Painter, doc: &Doc, canvas: &Canvas,
    settings: &ViewSettings<'_>, first: super::coords::Visual, last: super::coords::Visual,
) {
    draw_diagnostics(ui, painter, doc, canvas, settings, first, last);
    draw_inlays(ui, painter, doc, canvas, settings, first, last);
}

fn squiggle(painter: &Painter, x1: f32, x2: f32, baseline: f32, colour: Color32) {
    const STEP: f32 = 3.0;
    const AMPLITUDE: f32 = 1.25;
    let mut points: Vec<Pos2> = Vec::new();
    let mut x = x1;
    let mut up = true;
    while x < x2 {
        points.push(pos2(x, baseline + if up { -AMPLITUDE } else { AMPLITUDE }));
        x += STEP;
        up = !up;
    }
    points.push(pos2(x2, baseline + if up { -AMPLITUDE } else { AMPLITUDE }));
    if points.len() >= 2 {
        painter.add(Shape::line(points, Stroke::new(1.15, colour)));
    }
}

fn inlay_painter(
    ui: &Ui, font: &FontId, text: &str, colour: Color32,
) -> std::sync::Arc<egui::Galley> {
    ui.ctx().fonts_mut(|fonts| fonts.layout_no_wrap(text.to_owned(), font.clone(), colour))
}

/// Draw inlay hints as quiet annotations after the code on the rows they describe.
///
/// The text model has no virtual columns: an inline label would either cover the code after it
/// or move glyphs that the caret, selection and pointer measure separately. Until those share a
/// virtual-column layout, annotations stay after the row's code, where they cannot hide a
/// character. Wrapped rows and rows wider than the measured window omit them rather than guess.
pub(crate) fn draw_inlays(
    ui: &Ui, painter: &Painter, doc: &Doc, canvas: &Canvas, settings: &ViewSettings<'_>,
    first: Visual, last: Visual,
) {
    if settings.inlays.is_empty() || last <= first {
        return;
    }
    let map = settings.mapping();
    if map.wrap().is_some() {
        return;
    }
    let layout = make_layout(doc, map, settings.font_size);
    let entries: Vec<(usize, usize, usize)> = layout
        .places(map, first, last)
        .map(|place| (place.visual.get(), place.row.get(), place.chunk))
        .collect();
    let mut by_row: BTreeMap<usize, Vec<(usize, &LspInlayHint)>> = BTreeMap::new();
    for hint in settings.inlays {
        let (row, column) = doc.line_col(hint.byte.min(doc.len()));
        by_row.entry(row).or_default().push((column, hint));
    }
    for hints in by_row.values_mut() {
        hints.sort_by_key(|&(column, _)| column);
    }
    if by_row.is_empty() {
        return;
    }
    let palette = settings.palette;
    let font = FontId::new((settings.font_size * 0.92).max(8.0), settings.font.family.clone());
    let painter = painter.with_clip_rect(canvas.clip);
    for &(visual, row, chunk) in &entries {
        let Some(hints) = by_row.get(&row) else { continue };
        if chunk != 0 || canvas.long.is_some_and(|(long_row, ..)| long_row == row) {
            continue;
        }
        let line: RowText = row_text(doc, canvas, row, chunk, map.wrap());
        let rtl = super::viewer_rtl::pure(&line.text);
        let mixed = !rtl && super::viewer_mixed::visual(&line.text).is_some();
        if line.base != 0 || rtl || mixed {
            continue;
        }
        let chars = line.text.chars().count();
        // Only annotate a row whose whole text was measured; a cut row would place the label
        // before code that simply fell outside the window.
        if doc.line_prefix(row, chars.saturating_add(1)).chars().count() > chars {
            continue;
        }
        let y = canvas.row_y(Visual::of(visual));
        let (end, _) = columns_x(ui, &settings.font, canvas, &line, line.window.1, line.window.1);
        if end < canvas.gutter {
            continue;
        }
        let space = super::viewer_metrics::width(ui, " ", &font).max(1.0);
        let mut at = end + space * 3.0;
        for (_, hint) in hints {
            let colour = if hint.kind == 2 { palette.text3 } else { palette.text2 };
            let galley = inlay_painter(ui, &font, &hint.text, colour);
            let size = galley.size();
            if at + size.x > canvas.clip.right() - space * 2.0 {
                break;
            }
            let top = y + (canvas.row_h - size.y) * 0.5;
            painter.galley(pos2(at, top), galley, colour);
            at += size.x + space * 2.0;
        }
    }
}

impl Canvas {
    /// The word under the pointer, hit-tested against the final canvas with the same glyph
    /// measurement clicks use. Empty page beside a short line is never a hover target.
    pub(crate) fn pointer_hover(
        &self, ui: &Ui, doc: &Doc, settings: &ViewSettings<'_>, lines: usize, claimed: bool,
        pointer: Option<Pos2>,
    ) -> Option<crate::lsp::hover::PointerHover> {
        if !settings.editable || claimed {
            return None;
        }
        let pos = pointer
            .filter(|pos| self.clip.contains(*pos) && pos.x >= self.gutter)
            .filter(|_| !ui.input(|input| input.pointer.any_down()))?;
        let visual = self.place().row(pos.y);
        if visual.get() >= lines {
            return None;
        }
        let top = self.place().y(visual);
        if pos.y < top || pos.y > top + self.row_h {
            return None;
        }
        let at = self.glyph_index_at(ui, doc, settings.mapping(), pos.y, pos.x)?;
        let text = doc.text();
        let byte = crate::lsp::hover::word_char_at(&text, at)?;
        Some(crate::lsp::hover::PointerHover { byte, screen: pos })
    }
}

#[cfg(test)]
#[path = "viewer_lsp_tests.rs"]
mod tests;
