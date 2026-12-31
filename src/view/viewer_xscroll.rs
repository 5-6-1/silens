//! Horizontal scrolling: how far a long line can travel, and how the view follows the caret.
//!
//! The vertical axis has the whole document to scroll; the horizontal one only has the widest
//! visible row, so the bound is recomputed from what is on screen. That keeps a 500 MB file from
//! pretending to be a thousand screens wide because one row somewhere is long.

use egui::{Painter, Rect, Sense, pos2, vec2};

use crate::theme;

/// Height of the horizontal track, in points.
const TRACK: f32 = 12.0;

/// The widest row among `widths`, and how far the view may therefore scroll.
///
/// `viewport` is the width available for text. `max(0)` matters: a document that fits has no
/// horizontal travel at all, and a negative bound would let the text drift off the left edge.
pub(crate) fn max_x(widths: &[f32], viewport: f32) -> f32 {
    let widest = widths.iter().copied().fold(0.0_f32, f32::max);
    (widest + 16.0 - viewport).max(0.0)
}

/// Keep `caret_x` inside the text area, moving the view only as far as needed.
///
/// `margin` is the air kept on the far side, so the caret is never flush against the edge.
pub(crate) fn reveal(clip: Rect, caret_x: f32, x_offset: f32, max_x: f32, margin: f32) -> f32 {
    let left = clip.left() + margin;
    let right = clip.right() - margin;
    if caret_x > right {
        (x_offset + (caret_x - right)).clamp(0.0, max_x)
    } else if caret_x < left {
        (x_offset - (left - caret_x)).clamp(0.0, max_x)
    } else {
        x_offset
    }
}

/// Draw the horizontal bar under the text and report a scroll request.
pub(crate) fn bar(
    ui: &egui::Ui, painter: &Painter, viewport: Rect, x_offset: f32, max_x: f32, thickness: f32,
) -> Option<f32> {
    if max_x <= 0.0 {
        return None;
    }
    // A hairline at rest, the full track near the pointer: the same look as the vertical bar.
    let thickness = thickness.clamp(crate::configure::scroll_look::IDLE, TRACK);
    let hot = thickness > crate::configure::scroll_look::IDLE + 1.0;
    let track = Rect::from_min_max(
        pos2(viewport.left(), viewport.bottom() - thickness),
        pos2(viewport.right(), viewport.bottom()),
    );
    if hot {
        painter.rect_filled(track, thickness * 0.5, theme::hover());
    }
    let fraction = (viewport.width() / (viewport.width() + max_x)).clamp(0.0, 1.0);
    let thumb_w = (track.width() * fraction).max(40.0).min(track.width());
    let travel = (track.width() - thumb_w).max(0.0);
    let position = if max_x > 0.0 { (x_offset / max_x).clamp(0.0, 1.0) } else { 0.0 };
    let thumb = Rect::from_min_size(
        pos2(track.left() + travel * position, track.top() + 1.0),
        vec2(thumb_w, (thickness - 2.0).max(2.0)),
    );
    let grab = Rect::from_min_max(
        pos2(viewport.left(), viewport.bottom() - crate::configure::scroll_look::EDGE),
        pos2(viewport.right(), viewport.bottom()),
    );
    let response = ui.interact(grab, ui.make_persistent_id("view-xbar"), Sense::click_and_drag());
    let colour =
        if response.dragged() || response.hovered() { theme::text2() } else { theme::text3() };
    painter.rect_filled(thumb, (thickness - 2.0).max(2.0) * 0.5, colour);
    if travel <= 0.0 {
        return None;
    }
    if response.dragged() {
        let moved = ui.input(|input| input.pointer.delta().x);
        if moved != 0.0 {
            return Some((x_offset + moved / travel * max_x).clamp(0.0, max_x));
        }
        return None;
    }
    if response.clicked() {
        let pointer = ui.input(|input| input.pointer.interact_pos())?;
        let fraction = ((pointer.x - track.left() - thumb_w * 0.5) / travel).clamp(0.0, 1.0);
        return Some(fraction * max_x);
    }
    None
}

/// Points to scroll for a pointer that has left the text area sideways.
///
/// The same shape as the vertical rule: the further out the pointer, the faster it goes, so a
/// drag past the edge selects the way a reader expects.
pub(crate) fn drag_scroll(clip: Rect, x: f32) -> f32 {
    let overshoot = if x < clip.left() {
        x - clip.left()
    } else if x > clip.right() {
        x - clip.right()
    } else {
        return 0.0;
    };
    (overshoot * 0.5).clamp(-400.0, 400.0)
}

/// The push a sideways drag adds this frame.
///
/// A selection is not a drag: it stays after the button comes up, and reading it as "the reader
/// is dragging" scrolled the view a pixel a frame for as long as a selection was in hand and the
/// pointer happened to rest outside the text — a column beside the page drifted sideways while the
/// reader read. The button that is still held is the honest answer, and the selection only says
/// there is something to extend.
pub(crate) fn drag_push(
    pointer: Option<egui::Pos2>, held: bool, selection: bool, clip: Rect,
) -> f32 {
    if !held || !selection {
        return 0.0;
    }
    pointer.map_or(0.0, |at| drag_scroll(clip, at.x))
}

/// Width of the widest visible row, by the same advance model the wrapping uses.
///
/// How much of a row is walked for its width. A file can be one single line (`big_code_one_line.rs`
/// is 500 MB of them): measuring the whole line shaped 500 million characters every frame and the
/// window stopped responding. What is walked is a sample; the rest of the row is estimated from
/// the rate that sample measured, so the bar still reaches the last character of the line.
pub(crate) const MEASURED_CHARS: usize = super::wrap_map::LINE_CAP;

pub(crate) fn visible_row_widths(
    doc: &crate::doc_model::doc::Doc, map: super::mapping::Mapping<'_>,
    first: crate::geometry::coords::Visual, last: crate::geometry::coords::Visual,
    metrics: super::wrap::Metrics, table: Option<&super::row_width::RowWidth>,
) -> Vec<f32> {
    let (first, last) = (first.get(), last.get());
    (first..last)
        .map(|visual| {
            let line = map.row(crate::geometry::coords::Visual::of(visual)).get();
            // A row with a step table already knows its width, exactly once it has been walked.
            if let Some(table) =
                table.filter(|table| table.matches(line, doc.line_bytes(line), metrics))
            {
                return table.width();
            }
            // `line_prefix` copies at most the sample; `line_text` would copy the whole row first.
            let sample = doc.line_prefix(line, MEASURED_CHARS);
            let measured: f32 = sample.chars().map(|character| metrics.advance(character)).sum();
            let bytes = doc.line_bytes(line);
            if bytes <= sample.len() {
                return measured;
            }
            // The rest of the row at the rate the sample set. A line of 500 MB is no longer
            // reachable only up to its twentieth-thousandth character, which read as "the row
            // is shown incompletely" — the bar stopped a third of a screen into a minified file.
            let per_byte = measured / sample.len().max(1) as f32;
            measured + (bytes - sample.len()) as f32 * per_byte
        })
        .collect()
}

/// The longest visible row, when it is longer than measuring as it is drawn can cover.
///
/// Past this size the row is not measured from its first character every frame: a step table
/// (`super::row_width`) walks it once, so the page can draw from *any* column and reach the end.
pub(crate) const LONG_ROW_BYTES: usize = 256 * 1024;

/// The bound horizontal scrolling may reach this frame, for the rows on screen.
///
/// A document that fits gets no bar at all; a single long row still gives one that reaches its
/// last character. `table` is the step table of that row, when the tab has one.
#[allow(clippy::too_many_arguments)]
pub(crate) fn travel(
    doc: &crate::doc_model::doc::Doc, map: super::mapping::Mapping<'_>,
    first: crate::geometry::coords::Visual, last: crate::geometry::coords::Visual,
    metrics: super::wrap::Metrics, table: Option<&super::row_width::RowWidth>, viewport: f32,
) -> f32 {
    let widest = visible_row_widths(doc, map, first, last, metrics, table);
    max_x(&widest, viewport)
}

/// How many characters of a row the painter should shape.
///
/// A wrapped row is drawn across several visual lines up to the map's own cap; an unwrapped one
/// only what the screen holds, and no more: when the walk lags behind the bar the difference is
/// a million columns, and shaping them every frame is a leak with extra steps.
pub(crate) fn window_chars(
    viewport: f32, x_offset: f32, window_px: f32, gutter: f32, wrap: bool, font_size: f32,
) -> usize {
    if wrap {
        return super::wrap_map::LINE_CAP;
    }
    // The window has to reach the right edge of the viewport *at this scroll position*: bounding
    // it by two viewports of shaped text meant a row scrolled far enough was simply not drawn over
    // the part the reader was looking at. The bound that still applies is the row length at which
    // the step table takes over (`LONG_ROW_BYTES`), since past that the painter starts from a
    // boundary instead of from the row's first character.
    let reach = LONG_ROW_BYTES as f32 * font_size * super::text_util::ADVANCE_EM;
    let usable = (viewport + (x_offset - window_px) - gutter).clamp(0.0, reach);
    super::text_util::row_char_budget(usable, font_size)
}

/// The visible row that needs a step table, with its length in bytes.
pub(crate) fn longest_row(
    doc: &crate::doc_model::doc::Doc, first: crate::geometry::coords::Row,
    last: crate::geometry::coords::Row,
) -> Option<(usize, usize)> {
    let (first, last) = (first.get(), last.get());
    let mut longest: Option<(usize, usize)> = None;
    for row in first..last.max(first + 1) {
        let bytes = doc.line_bytes(row);
        if bytes > LONG_ROW_BYTES && longest.is_none_or(|(_, best)| bytes > best) {
            longest = Some((row, bytes));
        }
    }
    longest
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clip() -> Rect {
        Rect::from_min_max(pos2(100.0, 0.0), pos2(500.0, 600.0))
    }

    #[test]
    fn a_document_that_fits_has_no_horizontal_travel() {
        assert_eq!(max_x(&[100.0, 200.0], 400.0), 0.0);
    }

    #[test]
    fn the_bound_is_the_widest_row_plus_air() {
        // 600 wide in a 400 viewport: 200 of travel, plus the 16 points of air.
        assert_eq!(max_x(&[600.0], 400.0), 216.0);
    }

    #[test]
    fn a_visible_caret_does_not_move_the_view() {
        assert_eq!(reveal(clip(), 300.0, 0.0, 500.0, 8.0), 0.0);
    }

    #[test]
    fn a_caret_past_the_right_edge_scrolls_just_enough() {
        let moved = reveal(clip(), 520.0, 0.0, 500.0, 8.0);
        assert_eq!(moved, 28.0, "520 - (500 - 8)");
    }

    #[test]
    fn a_caret_left_of_the_edge_scrolls_back() {
        // The caret is 48 points left of the margin, so the view moves back by 48.
        assert_eq!(reveal(clip(), 60.0, 100.0, 500.0, 8.0), 52.0);
    }

    #[test]
    fn the_reveal_never_leaves_the_range() {
        assert_eq!(reveal(clip(), 10_000.0, 0.0, 100.0, 8.0), 100.0);
        assert_eq!(reveal(clip(), 0.0, 10.0, 100.0, 8.0), 0.0);
    }

    #[test]
    fn a_pointer_inside_the_view_asks_for_nothing() {
        assert_eq!(drag_scroll(clip(), 300.0), 0.0);
    }

    #[test]
    fn a_pointer_past_the_edge_scrolls_right() {
        assert!(drag_scroll(clip(), 560.0) > 0.0);
        assert!(drag_scroll(clip(), 40.0) < 0.0);
    }

    #[test]
    fn a_selection_nobody_is_dragging_pushes_nothing() {
        let at = Some(egui::pos2(560.0, 10.0));
        assert_eq!(drag_push(at, false, true, clip()), 0.0);
        assert_eq!(drag_push(at, true, false, clip()), 0.0);
        assert_eq!(drag_push(None, true, true, clip()), 0.0);
        assert!(drag_push(at, true, true, clip()) > 0.0);
    }
}
