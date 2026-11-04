//! The scrollbar: a track on the right edge with a draggable thumb.
//!
//! The viewer owns the scroll offset itself (a `ScrollArea` reported zero, which is why the
//! view once refused to move), so it must also draw its own bar. Without this, a file could
//! only be navigated with the wheel and the keyboard.

use egui::{Rect, Sense, pos2, vec2};

use crate::theme;

/// Width of the track, in points.
pub(crate) const TRACK: f32 = 10.0;

/// What the reader did to the bar this frame.
pub(crate) enum Drag {
    /// No interaction.
    None,
    /// The thumb is being dragged, or the track was clicked: a new scroll offset.
    Offset(f32),
}

/// Draw the bar and report any scroll request.
///
/// `viewport` is the text area on screen, `offset`/`max_offset` describe the document, and
/// `rows` are the visible row count so the thumb keeps a minimum size on huge files.
pub(crate) fn show(
    ui: &egui::Ui, painter: &egui::Painter, viewport: Rect, offset: f32, max_offset: f32,
    visible_rows: usize, total_rows: usize,
) -> Drag {
    if max_offset <= 0.0 {
        return Drag::None;
    }
    // The bar belongs on the right edge, where every editor puts it.
    let track = Rect::from_min_max(
        pos2(viewport.right() - TRACK, viewport.top()),
        pos2(viewport.right(), viewport.bottom()),
    );
    painter.rect_filled(track, TRACK * 0.5, theme::hover());

    // The thumb is proportional, but never thinner than a grabbable stub.
    let visible = visible_rows.max(1) as f32;
    let total = total_rows.max(1) as f32;
    let fraction = (visible / total).clamp(0.0, 1.0);
    let thumb_h = (track.height() * fraction).max(24.0).min(track.height());
    let travel = (track.height() - thumb_h).max(0.0);
    let position = if max_offset > 0.0 { (offset / max_offset).clamp(0.0, 1.0) } else { 0.0 };
    let thumb = Rect::from_min_size(
        pos2(track.left() + 1.0, track.top() + travel * position),
        vec2(TRACK - 2.0, thumb_h),
    );
    // A persistent id: `Id::unique` mints a new one per call, which makes egui treat the
    // bar as a brand-new widget every frame (and that was tens of milliseconds).
    let response =
        ui.interact(track, ui.make_persistent_id("view-scrollbar"), Sense::click_and_drag());
    let colour =
        if response.dragged() || response.hovered() { theme::text2() } else { theme::text3() };
    painter.rect_filled(thumb, (TRACK - 2.0) * 0.5, colour);

    let Some(pointer) = ui.input(|input| input.pointer.interact_pos()) else {
        return Drag::None;
    };
    if !response.dragged() && !response.clicked() {
        return Drag::None;
    }
    if travel <= 0.0 {
        return Drag::None;
    }
    // Grab the thumb where the reader pressed it when dragging inside the thumb, so the
    // first frame of a drag does not jump.
    let anchor = if response.dragged() && thumb.contains(pointer) {
        pointer.y - thumb.top()
    } else {
        thumb_h * 0.5
    };
    let ratio = ((pointer.y - anchor - track.top()) / travel).clamp(0.0, 1.0);
    Drag::Offset(ratio * max_offset)
}
