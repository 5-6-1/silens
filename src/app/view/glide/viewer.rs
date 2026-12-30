//! The one text view: gutter, rows, caret, selection, and input.
//!
//! It draws only the visible rows, so a file that fits in memory and one that does not go
//! through the same code. The editing side and the render side differ in one flag — whether
//! input is accepted — which is what keeps their pixels identical.

use egui::pos2;

use super::doc::Doc;
use super::text_util::{gutter_width, visible_rows};
use super::viewer_cue_marks as marks;

pub(crate) use super::viewer_settings::{TextPaint, ViewInputs, ViewOutcome, ViewSettings};

/// Draw the document and handle its input.
///
/// The offset is ours, not the scroll area's: one owner for "where the view is" is what
/// keeps the caret, the wheel, and paging from disagreeing.
pub(crate) fn view(
    ui: &mut egui::Ui, doc: &mut Doc, id: usize, settings: &mut ViewSettings<'_>,
) -> ViewOutcome {
    if std::env::var_os("SILENS_IME_LOG").is_some() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static VIEWS: AtomicUsize = AtomicUsize::new(0);
        eprintln!("[input] view #{}", VIEWS.fetch_add(1, Ordering::Relaxed) + 1);
    }
    let font = settings.font.clone();
    // Measured, not `1.5 × size`: the reader's face decides how tall a line is, and rows have to
    // be laid out at the height the glyphs are drawn at, or descenders reach into the row below.
    let measured = super::viewer_metrics::row_metrics(ui, &font);
    let row_h = measured.height;
    let metrics = super::wrap::Metrics { narrow: measured.narrow, wide: measured.wide };
    // No extra column for the fold arrows: the arrow takes the number's place for one frame.
    let gutter_width = gutter_width(settings.font_size, doc.line_count(), settings.gutter);
    const TOP_PAD: f32 = 6.0;
    ui.add_space(TOP_PAD);
    let full = ui.clip_rect();
    let clip = egui::Rect::from_min_max(
        full.min,
        pos2(full.right() - crate::configure::viewer_scroll::TRACK - 2.0, full.bottom()),
    );
    let viewport_h = clip.height();
    // Absolute, not a width: with a sidebar open this one line moves every position below.
    let gutter = clip.left() + gutter_width;

    // Soft wrap needs the width available for text, which is only known here.
    let usable = super::viewer_metrics::usable_width(clip, gutter_width, &metrics);
    // Which document row is at the top right now: a width change re-lays out the pixels under it,
    // so the row — not the pixel offset — is what the rebuild puts back at the top.
    let top_row = super::wrap_hold::top_row(settings, doc, viewport_h, row_h);
    let mut hold = super::wrap_hold::Hold::default();
    if settings.wrap_enabled {
        // Measured a few rows a frame, and left alone while the window edge is still moving.
        hold = super::wrap_hold::step(ui, doc, settings, usable, metrics, top_row, row_h);
    }
    // With wrap on, the scroll range is measured in visual lines, not rows.
    let lines = settings.mapping().total(super::coords::Row::of(doc.line_count())).max(1);

    // f64: a 47-million-row file would lose 8 px per row in f32.
    let content_height = lines as f64 * row_h as f64;
    // A page of slack past the end, so the last line can reach the top of the window instead of
    // being glued to the bottom edge — the one place a reader cannot scroll any further.
    let slack = viewport_h - row_h;
    let max_offset = (content_height + slack as f64 - viewport_h as f64).max(0.0) as f32;
    let max_offset = super::wrap_hold::lowest_max(max_offset, hold.phase, settings.offset);

    let mut offset = settings.offset.clamp(0.0, max_offset);
    if let Some(wanted) = hold.offset {
        // A fresh index for a new width: the row that was at the top goes back to the top.
        offset = wanted.clamp(0.0, max_offset);
    }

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
        crate::configure::viewer_scroll::fine_lines(ui, true) * row_h
    } else {
        super::viewer_wheel::wheel_delta(ui, row_h, viewport_h)
    };
    if wheel != 0.0 {
        offset = (offset - wheel).clamp(0.0, max_offset);
        // The reader is driving now: holding the old top row would fight the wheel.
        if let Some(slot) = settings.wrap_pin.as_mut() {
            **slot = None;
        }
        ui.ctx().request_repaint();
    }

    // egui can run one frame in several passes (multi-pass layout) and hands the same
    // events to each pass. Painting must run on every pass; input must run once.
    let accept_input = ui.ctx().current_pass_index() == 0;
    // Input has exactly one entry point: `configure::plain::apply` applies this frame's IME,
    // keys, pointer and clipboard in one place, once. Painting below never touches the document.
    // Which rows the reader is looking at right now: the input handlers need this to turn a
    // click into a row, and they run before any scrolling this frame causes.
    let (first, pre_input_last) = visible_rows(offset, viewport_h, row_h, lines);
    // Horizontal travel is bounded by the widest row on screen: a document that fits gets no
    // bar, and a single long line cannot drag the view a thousand screens to the right.
    let table = settings.row_width.as_deref().and_then(Option::as_ref);
    let mut max_x = if settings.wrap_enabled {
        0.0
    } else {
        super::viewer_xscroll::travel(
            doc,
            settings.mapping(),
            first,
            pre_input_last,
            metrics,
            table,
            clip.width() - gutter_width,
        )
    };
    let mut x_offset = settings.x_offset.clamp(0.0, max_x);
    let dx = super::viewer_wheel::wheel_dx(ui);
    if dx != 0.0 {
        x_offset = (x_offset - dx).clamp(0.0, max_x);
    }
    let mut changed = false;
    let mut scroll = 0.0;
    // Set when the reader picks something from the right-click menu.
    let mut menu = None;
    // Scroll the caret into view only when it moved. Doing it every frame is what made
    // the view snap back to the caret and made scrolling away impossible.
    let caret = super::helix_state::caret(ui.ctx(), doc);
    let follow = caret != *settings.followed;
    // The one geometry of this frame. Input reads it before it can move anything; the painter
    // reads the same value again once the input's scrolling has landed.
    let mut input_canvas =
        super::viewer_hit::Canvas::new(clip, gutter, row_h, settings, first, TOP_PAD, lines);
    input_canvas.last = pre_input_last;
    input_canvas.offset = offset;
    input_canvas.x_offset = x_offset;
    let long = if accept_input {
        let outcome =
            super::viewer_input_frame::run(ui, doc, id, settings, &input_canvas, follow, metrics);
        changed = outcome.applied.changed;
        scroll = outcome.applied.scroll + crate::configure::viewer_scroll::take(ui.ctx(), row_h);
        menu = outcome.applied.menu;
        outcome.long
    } else {
        // The read-only side takes no input, but it draws the same window of a long row.
        super::row_width::long_row(
            settings,
            doc,
            first,
            pre_input_last,
            metrics,
            x_offset,
            follow.then(|| doc.line_col(caret)),
        )
    };
    // The keys of this very frame may have moved the caret, and the read above happened before the
    // input pass ran. Reading it again here is what lets the frame that received the key scroll to
    // where the key put the cursor, instead of scrolling one frame late.
    let caret = super::helix_state::caret(ui.ctx(), doc);
    let follow = follow || caret != *settings.followed;
    offset = super::viewer_follow::scroll_to_caret(
        offset,
        super::viewer_follow::Wanted {
            follow,
            // A rebuild restores the top row; the caret did not move, so it does not pull back.
            holding: false,
            scroll,
            viewport_h,
            row_h,
            max_offset,
            centre: super::helix_centre::take(ui.ctx()),
        },
        doc,
        settings.mapping(),
        caret,
    );
    if follow {
        *settings.followed = caret;
    }

    super::viewer_debug::offset(offset, hold.offset, max_offset, lines, viewport_h, scroll, follow);
    super::viewer_debug::xscroll(x_offset, max_x);
    let painter = ui.painter().clone();
    // Input and caret-following may have moved the view; the painter needs the new range.
    let (first, last) = visible_rows(offset, viewport_h, row_h, lines);
    // The visible range moved, so the horizontal bound follows it.
    max_x = if settings.wrap_enabled {
        0.0
    } else {
        let table = settings.row_width.as_deref().and_then(Option::as_ref);
        super::viewer_xscroll::travel(
            doc,
            settings.mapping(),
            first,
            last,
            metrics,
            table,
            clip.width() - gutter_width,
        )
    };
    x_offset = x_offset.clamp(0.0, max_x);
    // Built once and completed as each decision lands: the pointer, the rows and the caret all
    // read this one value, so a click cannot disagree with the glyph it lands on.
    let mut canvas =
        super::viewer_hit::Canvas::new(clip, gutter, row_h, settings, first, TOP_PAD, lines);
    canvas.last = last;
    canvas.long = long;
    canvas.offset = offset;
    canvas.x_offset = x_offset;
    // A drag that leaves the text area sideways keeps scrolling, like the vertical rule, but only
    // while a button is held: a selection outlives the drag that made it.
    let push = super::viewer_xscroll::drag_push(
        ui.input(|i| i.pointer.interact_pos()),
        ui.input(|i| i.pointer.any_down()),
        doc.selection().is_some(),
        clip,
    );
    canvas.x_offset = (canvas.x_offset + push * 0.01).clamp(0.0, max_x);
    // The horizontal scroll is decided here, before a single row is drawn.
    if follow {
        canvas.x_offset = super::viewer_caret::hscroll(ui, doc, settings, caret, &canvas, max_x);
    }
    let window_px = long.map_or(0.0, |(_, _, _, px)| px);
    let wide_chars = super::viewer_xscroll::window_chars(
        clip.width(),
        canvas.x_offset,
        window_px,
        gutter_width,
        settings.wrap_enabled,
        settings.font_size,
    );
    let pointer_hover = canvas.pointer_hover(ui, doc, settings, lines, claimed, pointer);
    // The painter only needs positions near the viewport, so subtract the first row's
    // absolute position *before* narrowing to f32.
    super::viewer_debug::ime(ui.ctx(), doc);
    // Both bars are a hairline at rest and grow when the pointer comes near their edge.
    let (thick_v, thick_h) = settings.look.update(ui, clip);
    if let Some(next) =
        super::viewer_xscroll::bar(ui, &painter, clip, canvas.x_offset, max_x, thick_h)
    {
        canvas.x_offset = next;
    }
    // This frame's position, after the wheel, the drag and the clamp above had their say.
    let x_offset = canvas.x_offset;

    // The arrow is clicked, not typed into: the caret still lands on that row, which is where
    // the reader was going to read it anyway.
    let fold_toggle = accept_input
        .then(|| super::fold_gutter::click_toggle(ui, &canvas, settings, doc))
        .flatten();
    // Cues behind the text: the caret's row band.
    super::viewer_cues::caret_band(ui, &painter, &canvas, settings, doc, (first, last));

    // Selection band next, so the text draws over it. It runs character by character, so
    // selecting a few characters of a long row shows a few characters.
    crate::timing("before selection");
    super::viewer_selection::draw(ui, &painter, doc, &canvas, settings, &font, first, last);
    marks::draw_matches(ui, &painter, doc, &canvas, settings, first, last);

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
        row_h,
        first,
        last,
        wide_chars,
        metrics,
        long,
    });
    super::viewer_lsp::draw_overlays(ui, &painter, doc, &canvas, settings, first, last);
    if settings.editable {
        marks::indent_guides(ui, &painter, doc, &canvas, &font, first, last, settings);
    }
    // What this frame put on the rows, for `--cmd view` to read back: the same mapping and the
    // same ranges the painters above used, so a script can assert the screen instead of the model.
    let snapshot = super::view_snapshot::capture(ui, doc, &canvas, settings, first, last);
    // The completion list hangs under the caret's row: it is about what is not in the document
    // yet, so it floats instead of pushing rows around while it is open.
    let caret_anchor = super::viewer_anchor::caret_anchor(ui, doc, settings, &canvas, &font);
    super::viewer_anchor::paint_completion(ui, settings, caret_anchor, &canvas);
    // Labels last, so a jump's badges sit over the text they name.
    super::helix_label::paint(ui, &painter, doc, settings, &font, &canvas, long);
    super::viewer_caret::caret(ui, &painter, doc, settings, long, (&canvas, &font));

    marks::composition_underline(
        ui,
        &painter,
        doc,
        &canvas,
        &font,
        settings,
        first,
        last,
        settings.palette.accent,
    );

    {
        crate::timing("after rows");
    }
    offset = crate::configure::viewer_scroll::place(
        ui,
        full,
        offset,
        max_offset,
        last.get() - first.get(),
        lines,
        thick_v,
    );

    let long_row = settings.wrap_cache.as_ref().and_then(|map| map.long_row());
    ViewOutcome::new(
        changed,
        offset,
        x_offset,
        fold_toggle,
        menu,
        hold.phase,
        long_row,
        caret_anchor,
        pointer_hover,
        snapshot,
    )
}

#[cfg(test)]
#[path = "viewer_ime_tests.rs"]
mod viewer_ime_tests;
#[cfg(test)]
#[path = "viewer_parity_tests.rs"]
mod viewer_parity_tests;
#[cfg(test)]
#[path = "viewer_wrap_tests.rs"]
mod viewer_wrap_tests;
