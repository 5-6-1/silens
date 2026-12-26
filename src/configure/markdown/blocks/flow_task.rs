//! The circular task marker a task item wears instead of a bullet.
//!
//! The page drew a ring with a tick inside it when the item is done, and a ring alone when it is
//! not, so the mark is drawn rather than typed: `☐` falls back to a square in most faces, and a
//! square is what the page never showed.

use crate::theme::Palette;

/// Draw the box in the room a bullet would take.
pub(crate) fn draw(ui: &egui::Ui, rect: egui::Rect, checked: bool, palette: &Palette) {
    ui.painter().extend(shapes(rect, checked, palette));
}

/// The ring, and the tick that says the item is done.
pub(crate) fn shapes(rect: egui::Rect, checked: bool, palette: &Palette) -> Vec<egui::Shape> {
    // The mark stays a circle: a box that follows the theme's corner radius would read as a
    // different mark in every pack, and the ring is what the page drew.
    // A couple of points of air on every side: the ring sits in the bullet's room, so text that
    // starts right after the bullet should not touch it.
    let side = (rect.height() * 0.9).min(rect.width() - 4.0).max(10.0);
    let ring = egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(side));
    let outline = egui::Stroke::new(1.2, palette.text3);
    let mut shapes = vec![egui::Shape::circle_stroke(ring.center(), side / 2.0, outline)];
    if checked {
        let inset = side * 0.24;
        let tick = vec![
            egui::pos2(ring.left() + inset, ring.center().y),
            egui::pos2(ring.center().x, ring.bottom() - inset),
            egui::pos2(ring.right() - inset * 0.7, ring.top() + inset * 0.7),
        ];
        shapes.push(egui::Shape::line(tick, egui::Stroke::new(1.6, palette.text)));
    }
    shapes
}

#[cfg(test)]
#[path = "flow_task_tests.rs"]
mod tests;
