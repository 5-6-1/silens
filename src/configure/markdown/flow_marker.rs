//! The mark a list item shows: the page drew bullets as shapes, not as a glyph from the font.
//!
//! `•` and `◦` fall back to whatever the font happens to carry, which is a small dot of the
//! text's colour; the approved page drew a round bullet of its own, filled for a top-level item
//! and hollow for a nested one.

use crate::theme::Palette;

/// The dot in front of an item, in the room its marker was measured at.
pub(crate) fn draw(ui: &egui::Ui, rect: egui::Rect, nested: bool, palette: &Palette) {
    ui.painter().extend(shapes(rect, nested, palette));
}

/// The dot as shapes, so a test can read it without a window.
pub(crate) fn shapes(rect: egui::Rect, nested: bool, palette: &Palette) -> Vec<egui::Shape> {
    // A fifth of the line: the approved page's dots were 2.5 points across at the body size.
    let radius = (rect.height() * 0.19).max(2.0);
    // The dot's own left edge sits on the gutter's edge, which is where the `1` of an ordered
    // item starts, so bullets and numbers line up.
    let centre = egui::pos2(rect.left() + radius, rect.center().y);
    if nested {
        // A ring has to show its hole, so it is drawn a little wider than the dot and thin: at the
        // dot's own size the stroke fills the middle and the ring reads as a filled dot.
        let ring = radius * 1.25;
        vec![egui::Shape::circle_stroke(centre, ring, egui::Stroke::new(1.1, palette.text))]
    } else {
        vec![egui::Shape::circle_filled(centre, radius, palette.text)]
    }
}

#[cfg(test)]
#[path = "flow_marker_tests.rs"]
mod tests;
