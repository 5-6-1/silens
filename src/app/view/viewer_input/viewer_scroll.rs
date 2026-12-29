//! The scrollbar: a track on the right edge with a draggable thumb.
//!
//! The viewer owns the scroll offset itself (a `ScrollArea` reported zero, which is why the
//! view once refused to move), so it must also draw its own bar. Without this, a file could
//! only be navigated with the wheel and the keyboard.

use egui::{Rect, Sense, pos2, vec2};

use crate::theme;

/// Width of the track, in points.
pub(crate) const TRACK: f32 = 12.0;

/// A pointer this close to the edge still grabs the bar, even off the track.
const GRAB: f32 = 18.0;

/// The thumb never becomes a hairline: that is impossible to grab on a huge file.
const THUMB_MIN: f32 = 40.0;

/// What the reader did to the bar this frame.
pub(crate) enum Drag {
    /// No interaction.
    None,
    /// The thumb is being dragged, or the track was clicked: a new scroll offset.
    Offset(f32),
}

/// Ask the view to scroll this many rows next time it paints (`Ctrl-e` / `Ctrl-y`).
///
/// Where a key asks the view to move to: rows, not pixels. The viewer knows the row height, and a
/// request made during input is applied when the frame paints — one owner for "where the view is".
/// It lives in the tab's plain session so a request cannot leak into another tab's next frame.
pub(crate) fn ask(ctx: &egui::Context, rows: f32) {
    crate::configure::plain::session::with(ctx, |session| session.scroll_rows = rows);
}

/// The rows a key asked for this frame, if any. Read once: a request is spent when it is taken.
/// Takes the pending request in points. The request is in rows because only the frame that draws
/// the text knows the row height, and `Ctrl-e` / `Ctrl-y` (hx's `scroll_down` / `scroll_up`) move
/// the view without moving the caret.
pub(crate) fn take(ctx: &egui::Context, row_h: f32) -> f32 {
    let rows = crate::configure::plain::session::with(ctx, |session| {
        std::mem::take(&mut session.scroll_rows)
    });
    rows * row_h
}

/// Draw the bar and answer the offset to paint with.
///
/// The caller owns the scroll offset, so the bar returns the new one rather than writing it; the
/// painter is widened to the whole viewport because the bar lives outside the text clip.
pub(crate) fn place(
    ui: &egui::Ui, full: Rect, offset: f32, max_offset: f32, visible: usize, total: usize,
    width: f32,
) -> f32 {
    let painter = ui.painter().with_clip_rect(full);
    match show(ui, &painter, full, offset, max_offset, visible, total, width) {
        Drag::Offset(wanted) => wanted.clamp(0.0, max_offset),
        Drag::None => offset,
    }
}
/// Draw the bar and report any scroll request.
///
/// `viewport` is the text area on screen, `offset`/`max_offset` describe the document, and
/// `rows` are the visible row count so the thumb keeps a minimum size on huge files.
#[allow(clippy::too_many_arguments)]
pub(crate) fn show(
    ui: &egui::Ui, painter: &egui::Painter, viewport: Rect, offset: f32, max_offset: f32,
    visible_rows: usize, total_rows: usize, width: f32,
) -> Drag {
    if max_offset <= 0.0 {
        return Drag::None;
    }
    let fraction = (visible_rows.max(1) as f32 / total_rows.max(1) as f32).clamp(0.0, 1.0);
    draw(ui, painter, viewport, offset, max_offset, fraction, width)
}

/// The bar itself, for callers that measure the viewport in points rather than rows.
///
/// `fraction` is how much of the content is on screen (0..=1); the thumb is that share of the
/// track, so a short document gets a long thumb. The scroll areas in `configure` use this: they
/// know their own rect and content height, and the text viewer reaches it through [`show`].
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw(
    ui: &egui::Ui, painter: &egui::Painter, viewport: Rect, offset: f32, max_offset: f32,
    fraction: f32, width: f32,
) -> Drag {
    // At rest the bar is a hairline; near the pointer it grows to the full track (`Look`).
    let width = width.clamp(super::scroll_look::IDLE, TRACK);
    let hot = width > super::scroll_look::IDLE + 1.0;
    // The bar belongs on the right edge, where every editor puts it.
    let track = Rect::from_min_max(
        pos2(viewport.right() - width, viewport.top()),
        pos2(viewport.right(), viewport.bottom()),
    );
    if hot {
        // The track is only worth showing while the bar is wide: a hairline behind a hairline
        // is a stripe on the page.
        painter.rect_filled(track, width * 0.5, theme::hover());
    }

    // The thumb is proportional, but never thinner than a grabbable stub.
    let thumb_h = (track.height() * fraction).max(THUMB_MIN).min(track.height());
    let travel = (track.height() - thumb_h).max(0.0);
    let position = if max_offset > 0.0 { (offset / max_offset).clamp(0.0, 1.0) } else { 0.0 };
    let thumb = Rect::from_min_size(
        pos2(track.left() + 1.0, track.top() + travel * position),
        vec2((width - 2.0).max(2.0), thumb_h),
    );
    // A persistent id: `Id::unique` mints a new one per call, which makes egui treat the
    // bar as a brand-new widget every frame (and that was tens of milliseconds).
    // The grab area reaches left of the track, so the reader does not have to hit a
    // 12-point strip at the very edge of the window.
    let grab = Rect::from_min_max(
        pos2(viewport.right() - GRAB, track.top()),
        pos2(track.right(), track.bottom()),
    );
    let response =
        ui.interact(grab, ui.make_persistent_id("view-scrollbar"), Sense::click_and_drag());
    let colour =
        if response.dragged() || response.hovered() { theme::text2() } else { theme::text3() };
    painter.rect_filled(thumb, (width - 2.0).max(2.0) * 0.5, colour);

    let Some(pointer) = ui.input(|input| input.pointer.interact_pos()) else {
        return Drag::None;
    };
    if travel <= 0.0 {
        return Drag::None;
    }
    // A drag follows the pointer: the thumb moves exactly as far as the hand, instead of
    // the view teleporting to wherever the pointer happens to be.
    if response.dragged() {
        let moved = ui.input(|input| input.pointer.delta().y);
        if moved != 0.0 {
            return Drag::Offset(offset + moved / travel * max_offset);
        }
        return Drag::None;
    }
    // A click on the track centres the view there.
    if response.clicked() {
        return Drag::Offset(offset_for(pointer.y, track, thumb, max_offset));
    }
    Drag::None
}

/// Lines to scroll for a wheel notch over the bar itself: fine control for huge files.
pub(crate) fn fine_lines(ui: &egui::Ui, over_bar: bool) -> f32 {
    if !over_bar {
        return 0.0;
    }
    ui.input(|input| {
        input
            .raw
            .events
            .iter()
            .filter_map(|event| match event {
                egui::Event::MouseWheel { unit, delta, .. } => Some(match unit {
                    egui::MouseWheelUnit::Line => delta.y,
                    egui::MouseWheelUnit::Point => delta.y / 40.0,
                    egui::MouseWheelUnit::Page => delta.y * 10.0,
                }),
                _ => None,
            })
            .sum::<f32>()
    })
}

/// Scroll offset for a pointer at `y` on the track.
///
/// The thumb keeps its grab point, so a drag never jumps on its first frame; a click on
/// the track centres the view there. Both are proportional, which is what makes a
/// 659 000-line file navigable at all.
fn offset_for(y: f32, track: Rect, thumb: Rect, max_offset: f32) -> f32 {
    let travel = (track.height() - thumb.height()).max(0.0);
    if travel <= 0.0 {
        return 0.0;
    }
    let anchor = if thumb.contains(pos2(thumb.center().x, y)) {
        y - thumb.top()
    } else {
        thumb.height() * 0.5
    };
    let ratio = ((y - anchor - track.top()) / travel).clamp(0.0, 1.0);
    ratio * max_offset
}

#[cfg(test)]
mod tests {
    use super::*;

    fn geometry() -> (Rect, Rect) {
        let track = Rect::from_min_max(pos2(1090.0, 76.0), pos2(1100.0, 696.0));
        let thumb = Rect::from_min_size(pos2(1091.0, 76.0), vec2(8.0, 24.0));
        (track, thumb)
    }

    #[test]
    fn the_top_and_bottom_of_the_track_are_the_document_ends() {
        let (track, thumb) = geometry();
        let max_offset = 12_800_000.0;
        assert_eq!(offset_for(track.top(), track, thumb, max_offset), 0.0);
        assert!((offset_for(track.bottom(), track, thumb, max_offset) - max_offset).abs() < 1.0);
    }

    #[test]
    fn the_middle_of_the_track_is_the_middle_of_the_file() {
        let (track, thumb) = geometry();
        let max_offset = 12_800_000.0;
        let middle = offset_for(track.center().y, track, thumb, max_offset);
        assert!((middle / max_offset - 0.5).abs() < 0.02, "got {middle}");
    }

    #[test]
    fn a_drag_keeps_its_grab_point() {
        let (track, thumb) = geometry();
        let max_offset = 12_800_000.0;
        // Pressing the thumb's bottom edge must not jump: the offset matches the thumb.
        let grab = offset_for(thumb.bottom(), track, thumb, max_offset);
        assert!(grab < 1.0, "the first frame of a drag stays put, got {grab}");
    }
}
