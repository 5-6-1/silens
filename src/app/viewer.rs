//! The one text view: gutter, rows, caret, selection, and input.
//!
//! It draws only the visible rows, so a file that fits in memory and one that does not go
//! through the same code. The editing side and the render side differ in one flag — whether
//! input is accepted — which is what keeps their pixels identical.

use egui::{Rect, pos2, vec2};

use super::doc::Doc;
use super::text_util::{gutter_width, row_height, visible_rows};

pub(crate) use super::viewer_settings::{ViewOutcome, ViewSettings};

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
    let font = settings.font.clone();
    // Measured, not assumed: a wider family at the same size must wrap earlier.
    let metrics = super::viewer_metrics::wrap_metrics(ui, &font);
    let gutter_width = gutter_width(settings.font_size, doc.line_count());
    // Six points of air above the first row; flush against the menu bar read as cramped.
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

    // Soft wrap needs the width available for text, which is only known here.
    let usable = (clip.width() - gutter_width - 6.0).max(40.0);
    if settings.wrap_enabled {
        // The index is measured a few thousand rows a frame: a four-million-row file takes a
        // few seconds to become wrap-ready, and no frame blocks while it does.
        let stale = settings
            .wrap_cache
            .as_ref()
            .is_none_or(|map| !map.matches(usable, metrics) || map.rows() != doc.line_count());
        if stale {
            *settings.wrap_cache =
                Some(super::wrap_map::WrapMap::new(usable, metrics, doc.line_count()));
        }
        // A mapping is measured by a worker at full speed; stepping here as well would interleave
        // two writers into one index.
        if let Some(map) = settings.wrap_cache.as_mut()
            && !map.is_complete()
            && !settings.wrap_measured_elsewhere
            && map.extend_within(doc, super::wrap_map::INDEX_BUDGET)
        {
            ui.ctx().request_repaint();
        }
    }
    // With wrap on, the scroll range is measured in visual lines, not rows.
    let lines = match settings.wrap() {
        Some(map) => map.total().max(1),
        None => doc.line_count().max(1),
    };

    // f64: a 47-million-row file would lose 8 px per row in f32.
    let content_height = lines as f64 * row_h as f64;
    // A page of slack past the end, so the last line can be brought up to the top of the
    // window instead of being glued to the bottom edge — reading the last lines of a file is
    // the one place a reader cannot scroll any further, so it is exactly where they need room.
    let slack = viewport_h - row_h;
    let max_offset = (content_height + slack as f64 - viewport_h as f64).max(0.0) as f32;

    let mut offset = settings.offset.clamp(0.0, max_offset);

    // The wheel moves the view; the keys move the caret and let the view follow.
    //
    // Use the raw delta: the smoothed one is spread over several frames, and frames are
    // only produced on demand, so most of the motion was dropped and the wheel felt dead
    // on a big file. Three lines per notch, like every other editor.
    // Over the bar the wheel is fine: one line a notch, for placing the view on a huge
    // file instead of jumping tens of lines at a time.
    // Where the pointer is decides who owns the wheel. A panel or a dropdown can cover the
    // text, and egui reports those as wanting the pointer: scrolling a font list must not
    // scroll the document underneath it.
    let pointer = ui.input(|input| input.pointer.hover_pos());
    let over_text = pointer.is_some_and(|pos| clip.contains(pos));
    let over_bar = pointer.is_some_and(|pos| pos.x >= full.right() - 20.0 && full.contains(pos));
    let claimed = ui.ctx().egui_wants_pointer_input();
    let wheel = if !over_text && !over_bar || claimed {
        0.0
    } else if over_bar {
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
    let (first, pre_input_last) = visible_rows(offset, viewport_h, row_h, lines);
    // Horizontal travel is bounded by the widest row on screen: a document that fits gets no
    // bar, and a single long line cannot drag the view a thousand screens to the right.
    let widest = super::viewer_xscroll::visible_row_widths(doc, first, pre_input_last, metrics);
    // Wrapped rows always fit, so a wrapped view has no horizontal travel at all.
    let mut max_x = if settings.wrap_enabled {
        0.0
    } else {
        super::viewer_xscroll::max_x(&widest, clip.width() - gutter_width)
    };
    let mut x_offset = settings.x_offset.clamp(0.0, max_x);
    let dx = super::viewer_wheel::wheel_dx(ui);
    if dx != 0.0 {
        x_offset = (x_offset - dx).clamp(0.0, max_x);
    }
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
                x_offset,
                first,
                top_pad: TOP_PAD,
                lines,
                editable: settings.editable,
                font: settings.font.clone(),
                block_enter: settings.block_enter,
            },
            if settings.wrap_enabled { settings.wrap_cache.as_ref() } else { None },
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
        let (caret_line, caret_column) = doc.line_col(caret);
        // With wrap on, a row can sit several lines down from where its number suggests.
        let caret_visual = visual_of(settings, doc, caret_line, caret_column);
        let top = caret_visual as f32 * row_h;
        // A third from the top: scrolling the minimum put a jumped-to line on the last row.
        if top < offset || top + row_h > offset + viewport_h {
            offset = (top - viewport_h / 3.0).clamp(0.0, max_offset);
        }
        *settings.followed = caret;
    }

    if std::env::var_os("JUST_OPEN_TIMING").is_some() {
        eprintln!("[xscroll] x_offset={x_offset:.1} max_x={max_x:.1}");
    }
    let painter = ui.painter().clone();
    // Input and caret-following may have moved the view; the painter needs the new range.
    let (first, last) = visible_rows(offset, viewport_h, row_h, lines);
    // The visible range moved, so the horizontal bound follows it.
    let widest = super::viewer_xscroll::visible_row_widths(doc, first, last, metrics);
    max_x = if settings.wrap_enabled {
        0.0
    } else {
        super::viewer_xscroll::max_x(&widest, clip.width() - gutter_width)
    };
    x_offset = x_offset.clamp(0.0, max_x);
    // A drag that leaves the text area sideways keeps scrolling, like the vertical rule.
    if let Some(pointer) = ui.input(|input| input.pointer.interact_pos())
        && doc.selection().is_some()
    {
        let push = super::viewer_xscroll::drag_scroll(clip, pointer.x);
        if push != 0.0 {
            x_offset = (x_offset + push * 0.01).clamp(0.0, max_x);
        }
    }
    // How much of a row to shape. A wrapped row is drawn across several visual lines, so the
    // whole row is needed up to the same cap the map uses; an unwrapped row only needs what
    // is on screen *plus* what horizontal scrolling brings in. Getting either wrong is blank
    // paper over text the file has.
    let wide_chars = if settings.wrap_enabled {
        super::wrap_map::LINE_CAP
    } else {
        let usable_width = clip.width() + x_offset - gutter_width;
        super::text_util::row_char_budget(usable_width, settings.font_size)
    };
    // The painter only needs positions near the viewport, so subtract the first row's
    // absolute position *before* narrowing to f32.
    let top_of = |line: usize, offset: f32| {
        super::text_util::row_y(clip.top(), TOP_PAD, first, line, row_h, offset)
    };

    if std::env::var_os("JUST_OPEN_IME_LOG").is_some() {
        let (line, column) = doc.line_col(doc.caret());
        eprintln!("[input] buffer chars={} caret={line}:{column}", doc.text().chars().count());
    }

    if let Some(next) = super::viewer_xscroll::bar(ui, &painter, clip, x_offset, max_x) {
        x_offset = next;
    }
    let canvas = super::viewer_input::Canvas {
        clip,
        gutter,
        row_h,
        font_size: settings.font_size,
        offset,
        x_offset,
        screen_top: clip.top(),
        first,
        top_pad: TOP_PAD,
        lines,
    };

    // Cues behind the text: the caret's row band.
    if settings.editable {
        let (caret_line, caret_column) = doc.line_col(doc.caret());
        let visual = visual_of(settings, doc, caret_line, caret_column);
        if visual >= first && visual < last {
            super::viewer_cues::line_band(&painter, &canvas, visual);
        }
    }

    // Selection band next, so the text draws over it. It runs character by character, so
    // selecting a few characters of a long row shows a few characters.
    {
        crate::timing("before selection");
    }
    super::viewer_selection::draw(
        ui,
        &painter,
        doc,
        &canvas,
        if settings.wrap_enabled { settings.wrap_cache.as_ref() } else { None },
        &font,
        first,
        last,
        settings.palette.selection,
    );
    super::viewer_cues::draw_matches(ui, &painter, doc, &canvas, settings, first, last);

    {
        crate::timing("after selection");
    }
    super::viewer_rows::paint_rows(super::viewer_rows::Rows {
        ui,
        painter: &painter,
        doc,
        canvas: &canvas,
        settings,
        font: &font,
        first,
        last,
        wide_chars,
        metrics,
    });

    if settings.editable {
        super::viewer_cues::indent_guides(&painter, doc, &canvas, first, last);
        super::viewer_cues::bracket_box(&painter, doc, &canvas, first, last);
    }

    {
        let (line, column) = doc.line_col(doc.caret());
        let x = super::viewer_cues::caret_x(ui, doc, settings, gutter, x_offset, &font);
        // Only when the caret moved: a reader who scrolled sideways must be able to stay
        // there, the same rule the vertical axis follows. This runs on the read-only side too:
        // a search jumps the caret to the hit, and without the reveal the hit sat off screen to
        // the right — the highlight was there, just not in view.
        if follow {
            x_offset = super::viewer_xscroll::reveal(clip, x, x_offset, max_x, 24.0);
        }
        if settings.editable {
            let caret_visual = visual_of(settings, doc, line, column);
            painter.rect_filled(
                Rect::from_min_size(pos2(x, top_of(caret_visual, offset)), vec2(1.5, row_h)),
                0.0,
                settings.palette.text,
            );
        }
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

    {
        crate::timing("after rows");
    }
    let visible = last.saturating_sub(first);
    // The bar lives outside the text clip, so it needs a painter that reaches it.
    let bar_painter = ui.painter().with_clip_rect(full);
    if let super::viewer_scroll::Drag::Offset(wanted) =
        super::viewer_scroll::show(ui, &bar_painter, full, offset, max_offset, visible, lines)
    {
        offset = wanted.clamp(0.0, max_offset);
    }

    ViewOutcome { changed, offset, x_offset }
}

/// A row and column, resolved to the visual line that holds it (the row itself without wrap).
fn visual_of(settings: &ViewSettings<'_>, doc: &Doc, row: usize, column: usize) -> usize {
    match if settings.wrap_enabled { settings.wrap_cache.as_ref() } else { None } {
        Some(map) => map.visual_of(row, column, &doc.line_text(row)),
        None => row,
    }
}

#[cfg(test)]
#[path = "viewer_parity_tests.rs"]
mod viewer_parity_tests;
#[cfg(test)]
#[path = "viewer_wrap_tests.rs"]
mod viewer_wrap_tests;

#[cfg(test)]
#[path = "viewer_ime_tests.rs"]
mod viewer_ime_tests;
