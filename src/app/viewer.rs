//! The one text view: gutter, rows, caret, selection, and input.
//!
//! It draws only the visible rows, so a file that fits in memory and one that does not go
//! through the same code. The editing side and the render side differ in one flag — whether
//! input is accepted — which is what keeps their pixels identical.

use egui::{Align2, FontId, Rect, pos2, vec2};

use super::doc::Doc;
use super::text_util::{gutter_width, row_height, visible_rows};
use crate::theme;

/// What the view needs to know that is not in the document.
pub(crate) struct ViewSettings<'a> {
    pub(crate) font_size: f32,
    pub(crate) palette: &'a theme::Palette,
    /// Where the view is scrolled, in pixels, as stored for this tab.
    pub(crate) offset: f32,
    pub(crate) editable: bool,
    /// Whether to colour the rows by syntax, and which syntax.
    pub(crate) highlight: Option<String>,
    /// Search hits as byte ranges, and which one is current.
    pub(crate) matches: &'a [(usize, usize)],
    pub(crate) current_match: usize,
    /// Shaped rows, so a keystroke re-shapes only the row that changed.
    pub(crate) rows: &'a mut super::viewer_cache::RowCache,
    /// Enter and Tab belong to the find bar while it is open.
    pub(crate) block_enter: bool,
    /// The caret this tab last scrolled into view. A different caret is followed; the
    /// same caret is left alone, so the wheel and the scrollbar can move the view freely.
    pub(crate) followed: &'a mut usize,
}

/// What one frame did, so the caller can persist the result.
pub(crate) struct ViewOutcome {
    pub(crate) changed: bool,
    pub(crate) offset: f32,
}

/// Draw the document and handle its input.
///
/// The offset is ours, not the scroll area's: one owner for "where the view is" is what
/// keeps the caret, the wheel, and paging from disagreeing.
pub(crate) fn view(
    ui: &mut egui::Ui, doc: &mut Doc, id: usize, settings: &mut ViewSettings<'_>,
) -> ViewOutcome {
    if std::env::var_os("JUST_OPEN_IME_LOG").is_some() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static VIEWS: AtomicUsize = AtomicUsize::new(0);
        eprintln!("[input] view #{}", VIEWS.fetch_add(1, Ordering::Relaxed) + 1);
    }
    let row_h = row_height(settings.font_size);
    let font = FontId::monospace(settings.font_size);
    let gutter_width = gutter_width(settings.font_size, doc.line_count());
    let lines = doc.line_count().max(1);
    // Six pixels of air above the first row; the rows used to start flush against
    // the menu bar, which read as cramped.
    const TOP_PAD: f32 = 6.0;
    ui.add_space(TOP_PAD);
    let full = ui.clip_rect();
    // The bar owns the right edge; text and metrics stay clear of it.
    let clip = egui::Rect::from_min_max(
        full.min,
        pos2(full.right() - super::viewer_scroll::TRACK - 2.0, full.bottom()),
    );
    let viewport_h = clip.height();
    // Absolute, not a width: with a sidebar open the text area starts further right, and
    // every position below is `gutter + …`, so this one line moves all of them.
    let gutter = clip.left() + gutter_width;
    // f64: a 47-million-row file would lose 8 px per row in f32.
    let content_height = lines as f64 * row_h as f64;
    let max_offset = (content_height - viewport_h as f64).max(0.0) as f32;
    let mut offset = settings.offset.clamp(0.0, max_offset);

    // The wheel moves the view; the keys move the caret and let the view follow.
    //
    // Use the raw delta: the smoothed one is spread over several frames, and frames are
    // only produced on demand, so most of the motion was dropped and the wheel felt dead
    // on a big file. Three lines per notch, like every other editor.
    // Over the bar the wheel is fine: one line a notch, for placing the view on a huge
    // file instead of jumping tens of lines at a time.
    let over_bar = ui
        .input(|input| input.pointer.hover_pos())
        .is_some_and(|pos| pos.x >= full.right() - 20.0 && full.contains(pos));
    let wheel = if over_bar {
        super::viewer_scroll::fine_lines(ui, true) * row_h
    } else {
        super::viewer_wheel::wheel_delta(ui, row_h, viewport_h)
    };
    if wheel != 0.0 {
        offset = (offset - wheel).clamp(0.0, max_offset);
        ui.ctx().request_repaint();
    }

    // egui can run one frame in several passes (multi-pass layout) and hands the same
    // events to each pass. Painting must run on every pass; input must run once.
    let accept_input = ui.ctx().current_pass_index() == 0;
    // Input has exactly one door: `viewer_apply` applies this frame's IME, keys, pointer
    // and clipboard in one place, once. Painting below never touches the document.
    // Which rows the reader is looking at right now: the input handlers need this to turn a
    // click into a row, and they run before any scrolling this frame causes.
    let (first, _last) = visible_rows(offset, viewport_h, row_h, lines);
    let mut changed = false;
    let mut scroll = 0.0;
    if accept_input {
        let applied = super::viewer_apply::apply(
            ui,
            doc,
            &super::viewer_apply::Frame {
                clip,
                gutter,
                row_h,
                font_size: settings.font_size,
                offset,
                first,
                top_pad: TOP_PAD,
                lines,
                editable: settings.editable,
                block_enter: settings.block_enter,
            },
            id,
        );
        changed = applied.changed;
        scroll = applied.scroll;
    }
    if scroll != 0.0 {
        offset = (offset + scroll).clamp(0.0, max_offset);
    }
    // Scroll the caret into view only when it moved. Doing it every frame is what made
    // the view snap back to the caret and made scrolling away impossible.
    let caret = doc.caret();
    let follow = caret != *settings.followed;
    if follow {
        let (caret_line, _) = doc.line_col(caret);
        let top = caret_line as f32 * row_h;
        if top < offset {
            offset = top;
        } else if top + row_h > offset + viewport_h {
            offset = (top + row_h - viewport_h).clamp(0.0, max_offset);
        }
        *settings.followed = caret;
    }

    let painter = ui.painter().clone();
    // Input and caret-following may have moved the view; the painter needs the new range.
    let (first, last) = visible_rows(offset, viewport_h, row_h, lines);
    // A row shows what fits; a 1 MB line must not be copied and shaped whole.
    let wide_chars =
        (((clip.width() - gutter_width) / (settings.font_size * 0.6)).ceil() as usize + 8).max(64);
    // The painter only needs positions near the viewport, so subtract the first row's
    // absolute position *before* narrowing to f32.
    let top_of = |line: usize, offset: f32| {
        super::text_util::row_y(clip.top(), TOP_PAD, first, line, row_h, offset)
    };

    if std::env::var_os("JUST_OPEN_IME_LOG").is_some() {
        let (line, column) = doc.line_col(doc.caret());
        eprintln!("[input] buffer chars={} caret={line}:{column}", doc.text().chars().count());
    }

    let canvas = super::viewer_input::Canvas {
        clip,
        gutter,
        row_h,
        font_size: settings.font_size,
        offset,
        screen_top: clip.top(),
        first,
        top_pad: TOP_PAD,
        lines,
    };

    // Cues behind the text: the caret's row band.
    if settings.editable {
        let (caret_line, _) = doc.line_col(doc.caret());
        if caret_line >= first && caret_line < last {
            super::viewer_cues::line_band(&painter, &canvas, caret_line);
        }
    }

    // Selection band next, so the text draws over it.
    if let Some((from, to)) = doc.selection() {
        let (start, _) = doc.line_col(from);
        let (end, _) = doc.line_col(to);
        for line in start..=end {
            if line < first || line >= last {
                continue;
            }
            let y = top_of(line, offset);
            painter.rect_filled(
                Rect::from_min_max(pos2(gutter, y), pos2(clip.right() - 4.0, y + row_h)),
                0.0,
                settings.palette.selection,
            );
        }
    }

    super::viewer_cues::draw_matches(ui, &painter, doc, &canvas, settings, first, last);

    for line in first..last {
        let y = top_of(line, offset);
        painter.text(
            pos2(gutter - 6.0, y + row_h * 0.5),
            Align2::RIGHT_CENTER,
            (line + 1).to_string(),
            font.clone(),
            settings.palette.gutter,
        );
        let text = doc.line_prefix(line, wide_chars);
        if text.is_empty() {
            continue;
        }
        // A cached row is shaped once; only a changed row costs anything.
        let galley = match settings.highlight.as_deref() {
            Some(suffix) => {
                let mut job =
                    crate::highlight::highlighter().job(&text, Some(suffix), font.clone());
                for section in &mut job.sections {
                    section.format.line_height = Some(row_h);
                }
                ui.ctx().fonts_mut(|fonts| fonts.layout_job(job))
            }
            None => settings.rows.galley(ui, line, &text, &font, settings.palette.text, row_h),
        };
        painter.galley(pos2(gutter, y), galley, settings.palette.text);
    }

    if settings.editable {
        super::viewer_cues::indent_guides(&painter, doc, &canvas, first, last);
        super::viewer_cues::bracket_box(&painter, doc, &canvas, first, last);
    }

    if settings.editable {
        let (line, column) = doc.line_col(doc.caret());
        let prefix: String = doc.line_text(line).chars().take(column).collect();
        let x = gutter + super::viewer_metrics::width(ui, &prefix, &font);
        painter.rect_filled(
            Rect::from_min_size(pos2(x, top_of(line, offset)), vec2(1.5, row_h)),
            0.0,
            settings.palette.text,
        );
    }

    // The IME composition is text like any other; the underline is the only cue it needs,
    // and it is positioned by the same measurement as the caret.
    if let Some((from, to)) = doc.composition() {
        let (line, column) = doc.line_col(from);
        if line >= first && line < last {
            let before: String = doc.line_text(line).chars().take(column).collect();
            let composed: String = doc.slice(from, to);
            let x = gutter + super::viewer_metrics::width(ui, &before, &font);
            let width = super::viewer_metrics::width(ui, &composed, &font);
            let y = top_of(line, offset) + row_h - 1.5;
            painter.line_segment(
                [pos2(x, y), pos2(x + width, y)],
                egui::Stroke::new(1.0, settings.palette.accent),
            );
        }
    }

    let visible = last.saturating_sub(first);
    // The bar lives outside the text clip, so it needs a painter that reaches it.
    let bar_painter = ui.painter().with_clip_rect(full);
    if let super::viewer_scroll::Drag::Offset(wanted) =
        super::viewer_scroll::show(ui, &bar_painter, full, offset, max_offset, visible, lines)
    {
        offset = wanted.clamp(0.0, max_offset);
    }

    ViewOutcome { changed, offset }
}

#[cfg(test)]
#[path = "viewer_parity_tests.rs"]
mod viewer_parity_tests;

#[cfg(test)]
#[path = "viewer_ime_tests.rs"]
mod viewer_ime_tests;
