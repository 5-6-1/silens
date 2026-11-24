//! The eight zones that resize a frameless window.
//!
//! A frameless window has no system resize border, so the window draws its own: an eight point
//! band along each edge and corner, and dragging one moves that edge.

use crate::*;

impl App {
    /// The zones that move an edge, and the cursor they show.
    ///
    /// The edges are moved by this loop, not by the platform's resize loop.
    ///
    /// `BeginResize` hands the drag to a nested message loop the platform runs while the pointer is
    /// down; our frames still have to be produced inside it, and on this machine that is where a
    /// drag froze for seconds at a time (the frame log showed 2 ms of drawing followed by 2 s of
    /// nothing). Moving the edge here keeps every frame on the ordinary path: one resize step per
    /// frame, and no second loop. `JUST_OPEN_PLATFORM_RESIZE=on` asks for the platform's loop back,
    /// which is what the comparison needs.
    pub(crate) fn resize_zones(&mut self, ui: &egui::Ui, ctx: &egui::Context, full: egui::Rect) {
        const B: f32 = 8.0;
        const MIN: egui::Vec2 = egui::vec2(480.0, 320.0);
        let platform =
            std::env::var_os("JUST_OPEN_PLATFORM_RESIZE").is_some_and(|asked| asked == "on");

        // (west, north, east, south) per zone.
        let sides = [
            (false, true, false, false),
            (false, false, false, true),
            (true, false, false, false),
            (false, false, true, false),
            (true, true, false, false),
            (false, true, true, false),
            (true, false, false, true),
            (false, false, true, true),
        ];
        let zones = [
            egui::Rect::from_min_max(full.min, egui::pos2(full.max.x, full.min.y + B)),
            egui::Rect::from_min_max(egui::pos2(full.min.x, full.max.y - B), full.max),
            egui::Rect::from_min_max(full.min, egui::pos2(full.min.x + B, full.max.y)),
            egui::Rect::from_min_max(egui::pos2(full.max.x - B, full.min.y), full.max),
            egui::Rect::from_min_max(full.min, full.min + egui::vec2(B, B)),
            egui::Rect::from_min_max(
                egui::pos2(full.max.x - B, full.min.y),
                egui::pos2(full.max.x, full.min.y + B),
            ),
            egui::Rect::from_min_max(
                egui::pos2(full.min.x, full.max.y - B),
                egui::pos2(full.min.x + B, full.max.y),
            ),
            egui::Rect::from_min_max(egui::pos2(full.max.x - B, full.max.y - B), full.max),
        ];

        for (index, (sides, zone)) in sides.into_iter().zip(zones).enumerate() {
            let response =
                ui.interact(zone, egui::Id::unique(("resize-zone", index)), egui::Sense::drag());
            if response.hovered() {
                ctx.set_cursor_icon(resize_cursor(sides));
            }
            if platform {
                // Hand the drag to the platform: it owns the arithmetic and keeps the opposite
                // edge anchored, at the cost of a nested message loop.
                if response.drag_started() || response.clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(resize_direction(
                        sides,
                    )));
                }
            } else if response.dragged() {
                let delta = response.drag_delta();
                let (mut size, mut corner) = ctx.input(|input| {
                    let size = input.viewport().inner_rect.map_or(full.size(), |rect| rect.size());
                    let corner =
                        input.viewport().outer_rect.map_or(egui::Pos2::ZERO, |rect| rect.min);
                    (size, corner)
                });
                let (west, north, east, south) = sides;
                if west {
                    size.x -= delta.x;
                    corner.x += delta.x;
                }
                if east {
                    size.x += delta.x;
                }
                if north {
                    size.y -= delta.y;
                    corner.y += delta.y;
                }
                if south {
                    size.y += delta.y;
                }
                size = size.max(MIN);
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
                if west || north {
                    ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(corner));
                }
            }
        }
    }
}

/// Which native resize a zone asks for.
pub(crate) fn resize_direction(
    (west, north, east, south): (bool, bool, bool, bool),
) -> egui::viewport::ResizeDirection {
    use egui::viewport::ResizeDirection as Dir;
    match (west, north, east, south) {
        (true, true, ..) => Dir::NorthWest,
        (_, true, true, _) => Dir::NorthEast,
        (true, _, _, true) => Dir::SouthWest,
        (_, _, true, true) => Dir::SouthEast,
        (true, ..) => Dir::West,
        (_, true, ..) => Dir::North,
        (_, _, true, _) => Dir::East,
        _ => Dir::South,
    }
}

/// Pointer icon for a resize edge or corner.
fn resize_cursor((west, north, east, south): (bool, bool, bool, bool)) -> egui::CursorIcon {
    use egui::CursorIcon as Icon;
    match (west || east, north || south) {
        (true, true) if (west && north) || (east && south) => Icon::ResizeNwSe,
        (true, true) => Icon::ResizeNeSw,
        (true, false) => Icon::ResizeHorizontal,
        _ => Icon::ResizeVertical,
    }
}
