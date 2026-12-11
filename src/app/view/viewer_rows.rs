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

/// Characters of a row the parser reads.
///
/// The painter shapes only the window the screen holds, but the colour has to come from the whole
/// row: a row cut at the window's edge can cut a string open, and every row below it is then
/// painted as if it were still inside that string — the first row right, the rest of the screen
/// coloured like a string. 32 K characters is the whole row for any real file, and a bound for a
/// file that is one enormous line.
const PARSE_CHARS: usize = 32 * 1024;

/// Everything the row loop needs, bundled so the call has one argument per idea.
pub(crate) struct Rows<'a, 'b> {
    pub(crate) ui: &'a Ui,
    pub(crate) painter: &'a Painter,
    pub(crate) doc: &'a Doc,
    pub(crate) canvas: &'a Canvas,
    pub(crate) settings: &'a mut ViewSettings<'b>,
    pub(crate) font: &'a FontId,
    /// The measured height of one row, which the colouring job has to lay its lines out at.
    pub(crate) row_h: f32,
    pub(crate) first: super::coords::Visual,
    pub(crate) last: super::coords::Visual,
    pub(crate) wide_chars: usize,
    /// Character widths, measured from the font, for the chunk boundaries.
    pub(crate) metrics: super::wrap::Metrics,
    /// The row whose drawing starts part-way in, and where: `(row, start char, start byte, x of
    /// that character)`. Only a row too long to measure at once is ever drawn this way.
    pub(crate) long: Option<(usize, usize, usize, f32)>,
}

/// Paint every visible visual line, plus its row number when it starts a row.
pub(crate) fn paint_rows(rows: Rows<'_, '_>) {
    let Rows {
        ui,
        painter,
        doc,
        canvas,
        settings,
        font,
        row_h,
        first,
        last,
        wide_chars,
        metrics,
        long,
    } = rows;
    // Horizontal scrolling moves the text but not the row numbers, so the text is clipped at the
    // gutter: without that it slides over the numbers.
    let text_clip =
        egui::Rect::from_min_max(egui::pos2(canvas.gutter, canvas.clip.top()), canvas.clip.max);
    // A hairline where the numbers stop and the text starts. Without it a long file's eye runs
    // across the gutter; the old soft border was invisible on the dark card, so this uses the
    // palette's own border — the same line on paper and on a dark page.
    painter.vline(
        canvas.gutter - 4.0,
        canvas.clip.y_range(),
        egui::Stroke::new(1.0, settings.palette.border),
    );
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
    // Rainbow brackets: walk a slice of the file's depths every frame, so the colour reaches the
    // reader's row a second after opening the file instead of in one frozen second.
    if let Some(depths) = settings.brackets.as_deref_mut() {
        depths.grow(doc, doc.line_count(), super::brackets::BUDGET);
    }
    // Where the pointer is inside the arrow column, if it is there at all.
    let hover = super::fold_gutter::hovered(ui, canvas);
    // Whether that visual line opens a block: answered inside the loop, where its row is known.
    let mut hover_folds = false;
    // What one row is read for: the parser sees far past the screen, the painter only the window.
    let parse_chars = wide_chars.max(PARSE_CHARS);
    // The height the colouring job lays its lines out at, read once: the loop shadows `rows`.
    let line_height = row_h;

    for index in first.get()..last.get() {
        let visual = super::coords::Visual::of(index);
        let (row_index, chunk) = settings.mapping().resolve(visual);
        let row = row_index.get();
        let y = canvas.row_y(visual);
        // A row gives up its number only to a fold arrow that is really drawn there.
        let arrow_here = gives_up_its_number(
            settings.folds.as_deref_mut(),
            doc,
            hover.map(|h| h.get()),
            visual.get(),
            row_index.get(),
        );
        // The arrow under the pointer needs a yes/no the loop can work out where the row is known.
        if hover == Some(visual) && arrow_here {
            hover_folds = true;
        }
        // A column narrow enough to have given up its gutter draws no numbers either: the
        // margin was kept, the digits were not.
        if chunk == 0 && !arrow_here && settings.gutter {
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
                // A wrapped row is drawn by its wrap map, which was built from the row cut at the
                // window; unwrapped, the row is fetched whole so its colour reaches the next row.
                let chars = if settings.wrap_enabled { wide_chars } else { parse_chars };
                doc.line_prefix(row, chars)
            } else {
                doc.row_chunk(row, row_start.1, wide_chars).0
            };
            row_job = match (grammar.as_deref(), syntax.as_mut()) {
                (Some(grammar), Some(rows)) => Some(rows.job(
                    grammar,
                    doc,
                    parse_chars,
                    row,
                    &row_text,
                    super::syntax_rows::Face { font: font.clone(), line_height },
                )),
                (Some(grammar), None) => Some(crate::highlight::highlighter().job(
                    &row_text,
                    Some(grammar),
                    font.clone(),
                    line_height,
                )),
                _ => None,
            };
            // A row whose depth the walk has reached gets its brackets coloured by depth; the
            // rest of the row keeps the syntax colours, and the row is recoloured a frame later.
            if let Some(entry) =
                settings.brackets.as_deref().and_then(|depths| depths.entry_of(row))
                && row_start.0 == 0
                && let Some(job) = row_job.as_mut()
            {
                let (marks, _) = super::brackets::Lexer::start(entry).marks(&row_text, entry.depth);
                super::rainbow::apply(job, &row_text, &marks);
            }
            fetched_row = row;
        }
        let window = chunk_window(&row_text, chunk, wrap_of(settings), metrics, wide_chars);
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
                let text = crate::text::columns::slice(&row_text, window.0, window.1);
                if text.is_empty() {
                    continue;
                }
                settings.rows.galley(
                    ui,
                    visual.get(),
                    text,
                    font,
                    settings.palette.text,
                    canvas.row_h,
                )
            }
        };
        // Every visual line of a right-to-left row is mirrored and right-aligned, not just the
        // first: a wrapped row's later chunks are just as right-to-left as its first one.
        let rtl = super::viewer_rtl::pure(&row_text);
        let left = canvas.gutter + row_start.2 - canvas.x_offset;
        let galley_w = galley.size().x;
        // A row that mixes directions is painted run by run, each shaped from its own logical
        // text and placed in the order UAX #9 gives: the same positions as the reordered string,
        // but Arabic keeps the joining forms it got when it was shaped in logical order.
        let mixed = chunk == 0 && !rtl && super::viewer_mixed::visual(&row_text).is_some();
        let (mut parts, width) = if mixed {
            let parts = super::viewer_mixed::drawn_runs(
                ui,
                &row_text,
                font,
                settings.palette.text,
                canvas.row_h,
                left,
            );
            let width = parts.last().map_or(0.0, |(at, galley)| at + galley.size().x - left);
            (parts, width)
        } else if rtl {
            let shown = super::viewer_rtl::shown(galley);
            let x = canvas.clip.max.x - super::viewer_rtl::EDGE_MARGIN - shown.size().x;
            (vec![(x, shown)], galley_w)
        } else {
            (vec![(left, galley)], galley_w)
        };
        // A mixed row whose paragraph runs right to left hangs off the right edge: only the origin moves.
        if mixed {
            let delta = super::viewer_mixed::shift(
                &row_text,
                left,
                canvas.clip.max.x - super::viewer_rtl::EDGE_MARGIN,
                width,
            );
            for part in &mut parts {
                part.0 += delta;
            }
        }
        for (at, part) in &parts {
            painter.with_clip_rect(text_clip).galley(
                pos2(*at, y),
                part.clone(),
                settings.palette.text,
            );
        }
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
    let wrap = wrap_of(settings);
    if let Some(folds) = settings.folds.as_deref() {
        let palette = settings.palette;
        super::fold_gutter::arrows(super::fold_gutter::Arrows {
            painter,
            canvas,
            folds,
            doc,
            hover,
            hover_folds,
            wrap,
            closed: palette.gutter,
            open: palette.text,
        });
    }
}

/// The visual-line map, when wrap is on for this tab.
fn wrap_of<'a>(settings: &'a ViewSettings<'a>) -> Option<&'a super::wrap_map::WrapMap> {
    if settings.wrap_enabled { settings.wrap_cache.as_ref() } else { None }
}

/// Whether this row's number is replaced by a fold arrow for this frame.
///
/// A folded header keeps its triangle, because a fold that cannot be seen cannot be opened. Any
/// other row only gives its number up when the arrow would really be drawn there: the pointer
/// alone must not erase a number, or a row that cannot fold loses its number and gains nothing.
fn gives_up_its_number(
    folds: Option<&mut super::folds::Folds>, doc: &Doc, hover: Option<usize>, visual: usize,
    row: usize,
) -> bool {
    let Some(folds) = folds else {
        return false;
    };
    // The header half of the question: `hover` is not the pointer here, it is "the arrow stays".
    if super::fold_gutter::takes_the_number(Some(&*folds), None, visual, row) {
        return true;
    }
    if hover != Some(visual) {
        return false;
    }
    // The same test the arrow itself is drawn by, so the number and the arrow never both go.
    !folds.is_header(row) && folds.can_toggle(doc, row)
}

/// The character range of `row_text` that one visual line shows.
///
/// `cap` is how much text the screen can hold: a row may be read longer than that for the parser,
/// and only this window of it is painted.
fn chunk_window(
    row_text: &str, chunk: usize, wrap: Option<&super::wrap_map::WrapMap>,
    metrics: super::wrap::Metrics, cap: usize,
) -> (usize, usize) {
    let columns = row_text.chars().count();
    let Some(map) = wrap else {
        return (0, columns.min(cap));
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
    let byte_of = |column: usize| crate::text::columns::byte_of(&job.text, column);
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

// The tests live beside this file: a row's window and colours are large enough to fill it.
#[cfg(test)]
#[path = "viewer_rows_tests.rs"]
mod tests;
