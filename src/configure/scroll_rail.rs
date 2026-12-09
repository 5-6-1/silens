//! The scrollbar the page-like configurations draw for themselves.
//!
//! Markdown, JSON, CSV, hex, images and SVG all scroll inside an `egui::ScrollArea`, and egui's
//! own bar was invisible on this theme: its floating style starts at `floating_width` 2 and
//! `dormant_handle_opacity` 0, and this palette paints `widgets.inactive.bg_fill` — the handle's
//! colour — transparent. So the areas scrolled and gave no sign of it, which is what the reader
//! reported: 「当前 Markdown 等配置没有滚动条」.
//!
//! Rather than colour egui's widget slots (that would also repaint table headers and buttons),
//! these views draw the bar the text viewer already draws: a hairline at rest, a grabbable track
//! near the pointer. `app::view::viewer_scroll::draw` is the drawing; this module is the adapter
//! that lets an `egui::ScrollArea` use it, and nothing else.
//!
//! The offset still belongs to the `ScrollArea` (it owns the wheel, the drag and the clamping).
//! A drag on the bar is therefore recorded as a *request* for the next frame, the way
//! `viewer_scroll::ask` queues a keyboard scroll.

use crate::app::view::{scroll_look, viewer_scroll};

/// Where a pending offset for one view is kept between frames.
///
/// From the caller's salt alone, not from the `Ui`: the bar is drawn from the *child* ui the area
/// hands back, while the area itself is built from the parent — two different scope ids, and a key
/// built from the ui silently never matched (the bar drew, the drag was recorded, and the next frame
/// looked for it somewhere else). Two views of the same kind share the salt they already share: the
/// `ScrollArea`'s own `id_salt`, which is also all egui uses to tell them apart.
// egui 0.37 deprecated `Id::new` in favour of `IdSalt`, but an `IdSalt` only salts a *parent*
// id — and the two halves of this rail (the area, and the child ui that draws the bar) have
// different parents. One id made from the name is what is wanted here.
#[allow(deprecated)]
fn pending_key(salt: &str) -> egui::Id {
    egui::Id::new(("rail-offset", salt))
}

/// The scroll area for one of these views: no egui bar, and last frame's rail drag applied.
///
/// `area` is the caller's `ScrollArea` (vertical, or both, with its own `id_salt`); this only
/// turns off the bar egui would draw and spends a drag that was queued last frame.
pub(crate) fn area(ui: &egui::Ui, salt: &str, area: egui::ScrollArea) -> egui::ScrollArea {
    let area = area.scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden);
    match ui.ctx().data_mut(|data| data.remove_temp::<f32>(pending_key(salt))) {
        Some(offset) => area.vertical_scroll_offset(offset),
        None => area,
    }
}

/// The furthest the view can scroll, in points; `None` when everything already fits.
pub(crate) fn reachable(content: f32, viewport: f32) -> Option<f32> {
    let max = content - viewport;
    (max > 0.5).then_some(max)
}

/// Draw the bar over one shown area and queue whatever the reader did with it.
///
/// `viewport` is the region the reader can actually see. It cannot be read off the `Ui`: a
/// Markdown page drawn without wrapping is wider than its window, so the area's own rect — and
/// `inner_rect` with it — runs off the right edge, and a bar placed there is a bar nobody sees
/// (that was the first version). The caller passes the visible rect instead.
pub(crate) fn show(ui: &mut egui::Ui, salt: &str, viewport: egui::Rect, offset: f32, content: f32) {
    // Never outside the window: an unwrapped Markdown page's column is wider than the screen, and
    // whatever rect the caller has, the bar has to land where a reader can see and grab it.
    let rect = viewport.intersect(ui.ctx().content_rect());
    let Some(max) = reachable(content, rect.height()) else {
        return;
    };
    // The bar sits outside the area's clip — that is the whole point, the area's own rect runs off
    // the window — and egui clips a widget's *interaction* to its clip rect too. Without widening
    // it here the bar draws and nothing can grab it.
    let clip = ui.clip_rect();
    ui.set_clip_rect(clip.union(rect));
    // The pointer is only "near the bar" while it is near this area's right edge.
    let (width, _) = scroll_look::widths(ui, rect, ui.scope_id().with((salt, "rail-look")));
    let fraction = (rect.height() / content.max(1.0)).clamp(0.0, 1.0);
    // Past the area, not clipped by it: the bar sits on the edge, and its grab strip reaches
    // outside the viewport so the reader does not have to hit a 4-point line.
    let painter = ui.painter().with_clip_rect(clip.union(rect).expand(scroll_look::ACTIVE));
    let answer = viewer_scroll::draw(ui, &painter, rect, offset, max, fraction, width);
    ui.set_clip_rect(clip);
    if let viewer_scroll::Drag::Offset(wanted) = answer {
        ui.ctx().data_mut(|data| data.insert_temp(pending_key(salt), wanted.clamp(0.0, max)));
        ui.ctx().request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_that_fits_needs_no_bar() {
        assert_eq!(reachable(300.0, 400.0), None, "nothing to scroll, nothing to show");
        assert_eq!(reachable(400.0, 400.0), None);
    }

    #[test]
    fn a_long_page_can_reach_its_last_line() {
        assert_eq!(reachable(1600.0, 600.0), Some(1000.0));
    }

    /// The whole rail across a few frames: press on the bar, pull it down, and the area must be
    /// asked to move. This is the test the first version would have failed — it drew the bar,
    /// recorded the drag under an id built from the child `Ui`, and looked for it under the
    /// parent's, so the bar answered every frame and moved nothing.
    ///
    /// A frame before the press is required: egui resolves hit tests against the widget rects of
    /// the previous pass, so a bar created and pressed in the same frame never starts a drag.
    #[test]
    fn a_drag_on_the_bar_asks_the_area_to_move() {
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(400.0, 300.0));
        let grab = egui::pos2(399.0, 150.0);

        let frame = |events: Vec<egui::Event>| {
            let mut input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
            input.events = events;
            let mut out = ctx.run_ui(input, |ui| show(ui, "test", screen, 0.0, 3_000.0));
            out.textures_delta.clear();
        };

        frame(vec![]);
        frame(vec![
            egui::Event::PointerMoved(grab),
            egui::Event::PointerButton {
                pos: grab,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::default(),
            },
        ]);
        frame(vec![egui::Event::PointerMoved(egui::pos2(399.0, 190.0))]);

        let asked = ctx.data(|data| data.get_temp::<f32>(pending_key("test")));
        assert!(
            asked.is_some_and(|offset| offset > 0.0),
            "pulling the bar down must ask the area to scroll, got {asked:?}"
        );
    }

    /// The other half of the same fault: an offset queued on one frame must be handed to the
    /// `ScrollArea` on the next, even though the area lives in a different `Ui` scope.
    /// The other half of the same fault: the offset a drag queued must be spent by the area. Both
    /// halves have different parent `Ui`s, so a key built from either one only ever matched itself.
    #[test]
    fn a_queued_offset_is_spent_by_the_area() {
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(400.0, 300.0));
        assert!(reachable(3_000.0, screen.height()).is_some(), "the area can scroll at all");
        ctx.data_mut(|data| data.insert_temp(pending_key("spent"), 123.0));
        let mut out =
            ctx.run_ui(egui::RawInput { screen_rect: Some(screen), ..Default::default() }, |ui| {
                area(ui, "spent", egui::ScrollArea::vertical())
                    .auto_shrink([false, false])
                    .show(ui, |ui| ui.add_space(3_000.0));
            });
        out.textures_delta.clear();
        let left = ctx.data(|data| data.get_temp::<f32>(pending_key("spent")));
        assert_eq!(left, None, "the area did not take the offset the bar queued");
    }
}
