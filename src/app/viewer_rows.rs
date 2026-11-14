//! Painting the visible rows — wrapped or not.
//!
//! With wrap off, visual line `i` is row `i`: one visual line per row, as before the wrap work.
//! With wrap on, a row occupies several visual lines; the row number is painted only on the first
//! of them, and each visual line draws one chunk of the row's text.
//!
//! The part that matters for colouring: a chunk is a *slice of a row*, so it is coloured by
//! slicing the row's highlighted job, never by highlighting the chunk by itself. Highlighting a
//! continuation line as though it were a new line dropped the syntax context, which is how a
//! coloured first line ended up followed by monochrome continuations.

use egui::{Align2, FontId, Painter, Ui, pos2};

use super::doc::Doc;
use super::viewer::ViewSettings;
use super::viewer_hit::Canvas;

/// Everything the row loop needs, bundled so the call has one argument per idea.
pub(crate) struct Rows<'a, 'b> {
    pub(crate) ui: &'a Ui,
    pub(crate) painter: &'a Painter,
    pub(crate) doc: &'a Doc,
    pub(crate) canvas: &'a Canvas,
    pub(crate) settings: &'a mut ViewSettings<'b>,
    pub(crate) font: &'a FontId,
    pub(crate) first: usize,
    pub(crate) last: usize,
    pub(crate) wide_chars: usize,
    /// Character widths, measured from the font, for the chunk boundaries.
    pub(crate) metrics: super::wrap::Metrics,
    /// The row whose drawing starts part-way in, and where: `(row, start char, start byte, x of
    /// that character)`. Only a row too long to measure at once is ever drawn this way.
    pub(crate) long: Option<(usize, usize, usize, f32)>,
}

/// Paint every visible visual line, plus its row number when it starts a row.
pub(crate) fn paint_rows(rows: Rows<'_, '_>) {
    let Rows { ui, painter, doc, canvas, settings, font, first, last, wide_chars, metrics, long } =
        rows;
    // Horizontal scrolling moves the text but not the row numbers, so the text is clipped at the
    // gutter: without that it slides over the numbers.
    let text_clip =
        egui::Rect::from_min_max(egui::pos2(canvas.gutter, canvas.clip.top()), canvas.clip.max);
    // A row is fetched and highlighted once, then reused by each of its visual lines.
    let mut fetched_row = usize::MAX;
    let mut row_text = String::new();
    let mut row_job: Option<egui::text::LayoutJob> = None;
    // Where the fetched row starts, in characters and in x. Zero unless it is a long row drawn
    // from a step boundary: then the glyphs start there and are placed at that boundary's x.
    let mut row_start = (0usize, 0usize, 0.0f32);
    // A row is coloured from the row above it when the tab keeps its parser state, so a comment
    // or a string that spans rows keeps its colour; a view without state colours each row alone.
    let grammar = settings.highlight.clone();
    // Taken out of the settings for the frame so the loop can hold it mutably and still read
    // the palette and the folds; the caller hands it back next frame.
    let mut syntax = settings.syntax.take();
    // Where the pointer is inside the arrow column, if it is there at all.
    let hover = super::fold_gutter::hovered(ui, canvas);

    for visual in first..last {
        let (row, chunk) = settings.mapping().resolve(visual);
        let y = canvas.row_y(visual);
        // The row under the pointer trades its number for a fold arrow this frame.
        let arrow_here =
            super::fold_gutter::takes_the_number(settings.folds.as_deref(), hover, visual, row);
        if chunk == 0 && !arrow_here {
            painter.text(
                pos2(canvas.gutter - 6.0, y + canvas.row_h * 0.5),
                Align2::RIGHT_CENTER,
                (row + 1).to_string(),
                font.clone(),
                settings.palette.gutter,
            );
        }
        if row != fetched_row {
            row_start = match long {
                Some((long_row, chars, bytes, px)) if long_row == row => (chars, bytes, px),
                _ => (0, 0, 0.0),
            };
            // From a boundary, a window is enough: the text before it is off screen. From the
            // start of the row, the prefix is what a galley can hold.
            row_text = if row_start.0 == 0 {
                doc.line_prefix(row, wide_chars)
            } else {
                doc.row_chunk(row, row_start.1, wide_chars).0
            };
            row_job = match (grammar.as_deref(), syntax.as_mut()) {
                (Some(grammar), Some(rows)) => {
                    Some(rows.job(grammar, doc, wide_chars, row, &row_text, font.clone()))
                }
                (Some(grammar), None) => Some(crate::highlight::highlighter().job(
                    &row_text,
                    Some(grammar),
                    font.clone(),
                )),
                _ => None,
            };
            fetched_row = row;
        }
        let window = chunk_window(&row_text, chunk, wrap_of(settings), metrics);
        let galley = match row_job.as_ref() {
            Some(job) => {
                let mut sliced = slice_job(job, window.0, window.1);
                if sliced.text.is_empty() {
                    continue;
                }
                for section in &mut sliced.sections {
                    section.format.line_height = Some(canvas.row_h);
                }
                ui.ctx().fonts_mut(|fonts| fonts.layout_job(sliced))
            }
            None => {
                let text: String = row_text
                    .chars()
                    .skip(window.0)
                    .take(window.1.saturating_sub(window.0))
                    .collect();
                if text.is_empty() {
                    continue;
                }
                settings.rows.galley(ui, visual, &text, font, settings.palette.text, canvas.row_h)
            }
        };
        let width = galley.size().x;
        painter.with_clip_rect(text_clip).galley(
            pos2(canvas.gutter + row_start.2 - canvas.x_offset, y),
            galley,
            settings.palette.text,
        );
        // A folded block says how much it is hiding, where its text stops.
        if chunk == 0
            && let Some(fold) = settings.folds.as_deref().and_then(|folds| folds.header(row))
        {
            super::fold_gutter::marker(
                painter,
                pos2(
                    canvas.gutter - canvas.x_offset + width + super::fold_gutter::MARKER_GAP,
                    y + canvas.row_h * 0.5,
                ),
                fold.hidden(),
                FontId::proportional(canvas.font_size * 0.82),
                settings.palette.gutter,
            );
        }
    }
    // The arrows last, so they sit above any text that reached the gutter.
    if !settings.wrap_enabled {
        let palette = settings.palette;
        if let Some(folds) = settings.folds.as_deref_mut() {
            super::fold_gutter::arrows(
                painter,
                canvas,
                folds,
                doc,
                hover,
                palette.gutter,
                palette.text,
            );
        }
    }
}

/// The visual-line map, when wrap is on for this tab.
fn wrap_of<'a>(settings: &'a ViewSettings<'a>) -> Option<&'a super::wrap_map::WrapMap> {
    if settings.wrap_enabled { settings.wrap_cache.as_ref() } else { None }
}

/// The character range of `row_text` that one visual line shows.
fn chunk_window(
    row_text: &str, chunk: usize, wrap: Option<&super::wrap_map::WrapMap>,
    metrics: super::wrap::Metrics,
) -> (usize, usize) {
    let columns = row_text.chars().count();
    let Some(map) = wrap else {
        return (0, columns);
    };
    let starts = super::wrap::chunk_starts(row_text, map.usable(), metrics);
    let from = starts.get(chunk).copied().unwrap_or(0);
    let to = starts.get(chunk + 1).copied().unwrap_or(columns);
    (from, to)
}

/// The part of a layout job between two character columns.
///
/// Section ranges are byte ranges over the job's own text, so this walks them and appends each
/// overlap with that section's format; `LayoutJob::append` numbers the new job's sections itself.
fn slice_job(job: &egui::text::LayoutJob, from: usize, to: usize) -> egui::text::LayoutJob {
    let byte_of = |column: usize| {
        job.text.char_indices().nth(column).map_or(job.text.len(), |(offset, _)| offset)
    };
    let (from, to) = (byte_of(from), byte_of(to));
    let mut sliced = egui::text::LayoutJob::default();
    sliced.wrap.max_width = f32::INFINITY;
    for section in &job.sections {
        let start = section.byte_range.start.0.max(from);
        let end = section.byte_range.end.0.min(to);
        if start >= end {
            continue;
        }
        sliced.append(&job.text[start..end], 0.0, section.format.clone());
    }
    sliced
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job() -> egui::text::LayoutJob {
        let format = |color| egui::TextFormat {
            font_id: egui::FontId::monospace(10.0),
            color,
            ..Default::default()
        };
        let mut job = egui::text::LayoutJob::default();
        job.append("ab", 0.0, format(egui::Color32::RED));
        job.append("cdef", 0.0, format(egui::Color32::GREEN));
        job
    }

    #[test]
    fn a_slice_keeps_the_colours_of_the_part_it_takes() {
        let sliced = slice_job(&job(), 1, 5);
        assert_eq!(sliced.text, "bcde");
        assert_eq!(sliced.sections.len(), 2, "red then green");
        assert_eq!(sliced.sections[0].format.color, egui::Color32::RED);
        assert_eq!(sliced.sections[1].format.color, egui::Color32::GREEN);
    }

    #[test]
    fn a_slice_of_the_whole_job_is_the_whole_job() {
        let sliced = slice_job(&job(), 0, 6);
        assert_eq!(sliced.text, "abcdef");
        assert_eq!(sliced.sections.len(), 2);
    }

    #[test]
    fn a_window_is_a_character_range() {
        assert_eq!(
            chunk_window("abcdef", 0, None, super::super::wrap::Metrics::estimate(13.0)),
            (0, 6)
        );
    }
}
