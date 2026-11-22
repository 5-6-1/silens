//! The three chrome surfaces, so every floating thing is drawn the same way.
//!
//! Before this module there were six: a hand-painted card with a border and a frame label (the four
//! helix cards), an egui `Frame` with radius 8 and a `border` stroke (`find_bar`), one with radius 6
//! and a `hover` stroke (`complete_view`), one with radius 6 and no shadow (`outline_panel`), a
//! hand-painted card with a shadow (`busy`), and egui's own `Window` for the dialogs. Pills added
//! four more radii (3, 4, 6, 9) for one role. Everything below keeps the two numbers that already
//! existed — `radius_sm` (6) for panel corners and pills, `radius_md` (8) for floating cards —
//! and the palette decides every colour.

use super::{border, card, hover, is_dark, radius_md, radius_sm};

/// The shadow a floating surface casts. One value for all of them: the depth is the message.
fn shadow() -> egui::epaint::Shadow {
    egui::epaint::Shadow {
        offset: [0, 4],
        blur: 16,
        spread: 0,
        color: egui::Color32::from_black_alpha(if is_dark() { 90 } else { 30 }),
    }
}

/// A floating card: card fill, a hairline border, rounded corners, and the shadow.
///
/// The caller adds its own padding, because how roomy a card is follows what is inside it.
pub(crate) fn surface() -> egui::Frame {
    egui::Frame::new()
        .fill(card())
        .stroke(egui::Stroke::new(1.0, border()))
        .corner_radius(radius_md())
        .shadow(shadow())
}

/// A chip: the small capsule used by the title bar, the status strip, and inline badges.
pub(crate) fn chip() -> egui::Frame {
    egui::Frame::new().fill(hover()).corner_radius(radius_sm())
}

/// Paints a floating card straight onto a painter.
///
/// The helix cards and the busy overlay place their contents themselves (rows on fixed heights,
/// a label written over the border), so they cannot use a `Frame`; this is the same surface as
/// [`surface`] in painter form.
pub(crate) fn paint_surface(painter: &egui::Painter, rect: egui::Rect) {
    painter.add(shadow().as_shape(rect, radius_md()));
    painter.rect_filled(rect, radius_md(), card());
    painter.rect_stroke(
        rect,
        radius_md(),
        egui::Stroke::new(1.0, border()),
        egui::StrokeKind::Inside,
    );
}

/// Paints the background of a row or a small inline capsule.
///
/// One radius for every row in the application: menus, the outline, the sidebar tree, and the
/// syntax swatches used to sit on 3, 4, and 6.
pub(crate) fn paint_chip(painter: &egui::Painter, rect: egui::Rect, fill: egui::Color32) {
    painter.rect_filled(rect, radius_sm(), fill);
}
