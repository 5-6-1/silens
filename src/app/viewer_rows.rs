//! Painting the visible rows — wrapped or not.
//!
//! With wrap off, visual line `i` is row `i` and nothing changes: this file paints exactly what
//! the viewer painted before the wrap work started. With wrap on, a row occupies several visual
//! lines; the row number is painted only on the first of them, and each visual line draws one
//! chunk of the row's text.

use egui::{Align2, FontId, Painter, Ui, pos2};

use super::doc::Doc;
use super::viewer::ViewSettings;
use super::viewer_hit::Canvas;

/// Paint every visible visual line, plus its row number when it starts a row.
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
}

pub(crate) fn paint_rows(rows: Rows<'_, '_>) {
    let Rows { ui, painter, doc, canvas, settings, font, first, last, wide_chars } = rows;
    let font_size = settings.font_size;
    // A wrapped row's text is fetched once and reused by all of its visual lines.
    // Horizontal scrolling moves the text but not the row numbers, so the text is
    // clipped at the gutter: without that it slides over the numbers.
    let text_clip =
        egui::Rect::from_min_max(egui::pos2(canvas.gutter, canvas.clip.top()), canvas.clip.max);
    let mut fetched_row = usize::MAX;
    let mut row_text = String::new();

    for visual in first..last {
        let (row, chunk) = match wrap_of(settings) {
            Some(map) => map.resolve(visual),
            None => (visual, 0),
        };
        let y = canvas.row_y(visual);
        if chunk == 0 {
            painter.text(
                pos2(canvas.gutter - 6.0, y + canvas.row_h * 0.5),
                Align2::RIGHT_CENTER,
                (row + 1).to_string(),
                font.clone(),
                settings.palette.gutter,
            );
        }
        if row != fetched_row {
            row_text = doc.line_prefix(row, wide_chars);
            fetched_row = row;
        }
        let text = chunk_text(&row_text, chunk, wrap_of(settings), font_size);
        if text.is_empty() {
            continue;
        }
        // A cached row is shaped once; only a changed row costs anything.
        let galley = match settings.highlight.as_deref() {
            Some(suffix) => {
                let mut job =
                    crate::highlight::highlighter().job(&text, Some(suffix), font.clone());
                for section in &mut job.sections {
                    section.format.line_height = Some(canvas.row_h);
                }
                ui.ctx().fonts_mut(|fonts| fonts.layout_job(job))
            }
            None => {
                settings.rows.galley(ui, visual, &text, font, settings.palette.text, canvas.row_h)
            }
        };
        painter.with_clip_rect(text_clip).galley(
            pos2(canvas.gutter - canvas.x_offset, y),
            galley,
            settings.palette.text,
        );
    }
}

/// The visual-line map, when wrap is on for this tab.
fn wrap_of<'a>(settings: &'a ViewSettings<'a>) -> Option<&'a super::wrap_map::WrapMap> {
    if settings.wrap_enabled { settings.wrap_cache.as_ref() } else { None }
}

/// The slice of a row that one visual line shows.
fn chunk_text(
    row_text: &str, chunk: usize, wrap: Option<&super::wrap_map::WrapMap>, font_size: f32,
) -> String {
    let Some(map) = wrap else {
        return row_text.to_owned();
    };
    if chunk == 0 {
        // The common case: only split when the row really has more than one visual line.
        let starts = super::wrap::chunk_starts(row_text, map.usable(), font_size);
        if starts.len() == 1 {
            return row_text.to_owned();
        }
        return row_text.chars().take(starts[1]).collect();
    }
    let starts = super::wrap::chunk_starts(row_text, map.usable(), font_size);
    let from = starts.get(chunk).copied().unwrap_or(0);
    let to = starts.get(chunk + 1).copied().unwrap_or_else(|| row_text.chars().count());
    row_text.chars().skip(from).take(to.saturating_sub(from)).collect()
}
