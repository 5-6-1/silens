//! Cues painted behind and over the text: the current-line band, indentation guides, and the
//! search hits.
//!
//! They take the same canvas the rows are drawn with, so they cannot drift from the text.

use egui::{Painter, Rect, Stroke, pos2, vec2};

use super::coords::Visual;
use super::doc::Doc;
use super::viewer::ViewSettings;
use crate::configure::plain::Canvas;
use crate::theme;

/// Most characters measured to place the caret in one frame. A screen holds a few hundred; a
/// caret a hundred million columns away is placed by its monospace advance instead, and the step
/// table catches up until the exact answer is a small window again.
const PLACE_CAP: usize = 4_096;

/// Where a row is drawn from: `(start char, start byte, start x)`.
///
/// Zeroes for a row drawn from its start, which is every row but one: the painter takes a window
/// into a row too long to shape at once, and a cue that read such a row from column 0 would walk
/// past every character before the caret on every frame.
fn drawn_from(canvas: &Canvas, row: usize) -> (usize, usize, f32) {
    match canvas.long {
        Some((long_row, chars, bytes, px)) if long_row == row => (chars, bytes, px),
        _ => (0, 0, 0.0),
    }
}

/// One character's advance in the reader's own font.
///
/// It used to be `size * 0.6`, the monospace table: at a hundred million columns the caret and
/// the bands then snapped to a grid the drawn glyphs do not have.
fn canvas_advance(ui: &egui::Ui, font: &egui::FontId) -> f32 {
    super::viewer_metrics::width(ui, "0", font).max(1.0)
}

/// A soft band behind the caret's row.
pub(crate) fn line_band(painter: &Painter, canvas: &Canvas, line: super::coords::Visual) {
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
    ui: &egui::Ui, painter: &Painter, canvas: &Canvas, settings: &ViewSettings<'_>, doc: &Doc,
    page: (super::coords::Visual, super::coords::Visual),
) {
    if !settings.caret {
        return;
    }
    let (row, column) = doc.line_col(super::helix_state::caret(ui.ctx(), doc));
    let visual = settings.mapping().visual_of_doc(
        doc,
        super::coords::Row::of(row),
        super::coords::Column::of(column),
    );
    if visual >= page.0 && visual < page.1 {
        line_band(painter, canvas, visual);
    }
}

/// One hairline per indent level, drawn in the blank columns so no glyph is covered.
pub(crate) fn indent_guides(
    ui: &egui::Ui, painter: &Painter, doc: &Doc, canvas: &Canvas, font: &egui::FontId,
    first: Visual, last: Visual,
) {
    let (first, last) = (first.get(), last.get());
    let guide = theme::guide();
    let advance = super::viewer_metrics::width(ui, " ", font).max(1.0);
    // A row can be a megabyte long, and this runs for every visible row every frame; the
    // indentation is at the front, so 64 characters settle it.
    for line in first..last {
        let text = doc.line_prefix(line, 64);
        let spaces = text.chars().take_while(|character| *character == ' ').count();
        let depth = spaces / 4;
        if depth == 0 {
            continue;
        }
        let top = canvas.row_y(super::coords::Visual::of(line));
        for level in 1..=depth {
            let x = canvas.gutter + level as f32 * 4.0 * advance;
            painter.vline(x, top..=top + canvas.row_h, Stroke::new(1.0, guide));
        }
    }
}

/// A band behind every visible search hit; the current one is drawn warmer.
pub(crate) fn draw_matches(
    ui: &egui::Ui, painter: &egui::Painter, doc: &Doc, canvas: &Canvas,
    settings: &ViewSettings<'_>, first: Visual, last: Visual,
) {
    let (first, last) = (first.get(), last.get());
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
    // The reader's own face: a band measured in the monospace table covered the wrong glyphs
    // on every font but the default one.
    let font_id = settings.font.clone();
    let advance = super::viewer_metrics::width(ui, " ", &font_id).max(1.0);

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
        let (base, base_byte, base_px) = drawn_from(canvas, line);
        if column < base {
            continue;
        }
        let column_in = column - base;
        let line_text = if base == 0 {
            doc.line_prefix(line, column.saturating_add(hit_chars).saturating_add(64))
        } else {
            doc.row_chunk(line, base_byte, column_in.saturating_add(hit_chars).saturating_add(64)).0
        };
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
            None => (line, 0, column_in + line_text.chars().count().saturating_sub(column_in)),
        };
        if visual < first || visual >= last {
            continue;
        }
        // A hit entirely right of this chunk belongs to the next one.
        if column_in >= chunk_end && chunk_end > chunk_start {
            continue;
        }
        let shown = hit_chars.min(chunk_end.saturating_sub(column_in));
        if shown == 0 {
            continue;
        }
        let hit: String = line_text.chars().skip(column_in).take(shown).collect();
        let width = super::viewer_metrics::width(ui, &hit, &font_id);
        let prefix: String =
            line_text.chars().skip(chunk_start).take(column_in - chunk_start).collect();
        let x = canvas.gutter + base_px - canvas.x_offset
            + super::viewer_metrics::width(ui, &prefix, &font_id);
        let y = canvas.row_y(super::coords::Visual::of(visual));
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
    span: (super::coords::Visual, super::coords::Visual), accent: egui::Color32,
) {
    let (first, last) = (span.0.get(), span.1.get());
    let Some((from, to)) = doc.composition() else {
        return;
    };
    let (line, column) = doc.line_col(from);
    let line_visual = super::coords::Visual::of(line);
    if line < first || line >= last {
        return;
    }
    // Bounded: the row may be a megabyte long and only the part before the caret is used.
    let before = doc.line_prefix(line, column);
    let composed: String = doc.slice(from, to);
    let x = canvas.gutter - canvas.x_offset + super::viewer_metrics::width(ui, &before, font);
    let width = super::viewer_metrics::width(ui, &composed, font);
    let y = canvas.row_y(line_visual) + canvas.row_h - 1.5;
    painter.line_segment([pos2(x, y), pos2(x + width, y)], Stroke::new(1.0, accent));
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
    ui: &egui::Ui, doc: &Doc, at: usize, settings: &ViewSettings<'_>,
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
    let chunk_start = match settings.wrap() {
        Some(map) => map.chunk_of(column, &line_text).1,
        None => 0,
    };
    let chunk_start = if base == 0 { chunk_start } else { 0 };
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
