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
    ui: &egui::Ui, painter: &Painter, viewport: Rect, x_offset: f32, max_x: f32,
) -> Option<f32> {
    if max_x <= 0.0 {
        return None;
    }
    let track = Rect::from_min_max(
        pos2(viewport.left(), viewport.bottom() - TRACK),
        pos2(viewport.right(), viewport.bottom()),
    );
    painter.rect_filled(track, TRACK * 0.5, theme::hover());
    let fraction = (viewport.width() / (viewport.width() + max_x)).clamp(0.0, 1.0);
    let thumb_w = (track.width() * fraction).max(40.0).min(track.width());
    let travel = (track.width() - thumb_w).max(0.0);
    let position = if max_x > 0.0 { (x_offset / max_x).clamp(0.0, 1.0) } else { 0.0 };
    let thumb = Rect::from_min_size(
        pos2(track.left() + travel * position, track.top() + 1.0),
        vec2(thumb_w, TRACK - 2.0),
    );
    let response = ui.interact(track, ui.make_persistent_id("view-xbar"), Sense::click_and_drag());
    let colour =
        if response.dragged() || response.hovered() { theme::text2() } else { theme::text3() };
    painter.rect_filled(thumb, (TRACK - 2.0) * 0.5, colour);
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

/// Width of the widest visible row, by the same advance model the wrapping uses.
/// How much of a row the scroll bar measures. A file can be one single line (`big_code_one_line.rs`
/// was 500 MB of them): measuring the whole line shaped 500 million characters every frame and the
/// window stopped responding. The same cap as the wrap map keeps the two consistent.
pub(crate) const MEASURED_CHARS: usize = super::wrap_map::LINE_CAP;

pub(crate) fn visible_row_widths(
    doc: &super::doc::Doc, map: super::mapping::Mapping<'_>, first: usize, last: usize,
    metrics: super::wrap::Metrics,
) -> Vec<f32> {
    (first..last)
        .map(|visual| {
            let line = map.row(visual);
            // `line_prefix` copies at most the cap; `line_text` would copy the whole row first.
            doc.line_prefix(line, MEASURED_CHARS)
                .chars()
                .map(|character| metrics.advance(character))
                .sum()
        })
        .collect()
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
}
