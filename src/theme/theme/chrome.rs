//! The three chrome surfaces, so every floating thing is drawn the same way.
//!
//! Before this module there were six: a hand-painted card with a border and a frame label (the four
//! helix cards), an egui `Frame` with radius 8 and a `border` stroke (`find_bar`), one with radius 6
//! and a `hover` stroke (`complete_view`), one with radius 6 and no shadow (`outline_panel`), a
//! hand-painted card with a shadow (`busy`), and egui's own `Window` for the dialogs. Pills added
//! four more radii (3, 4, 6, 9) for one role. Everything below keeps the two numbers that already
//! existed — `radius_sm` (6) for panel corners and pills, `radius_md` (8) for floating cards.
//! Surface fills and borders come from the palette; shadows use a fixed black alpha selected for
//! light or dark mode.

use super::{Surface, border, hover, is_dark, radius_md, radius_sm, surface as level};

/// The shadow a floating surface casts. One value for all of them: the depth is the message.
fn shadow() -> egui::epaint::Shadow {
    egui::epaint::Shadow {
        offset: [0, 6],
        blur: 20,
        spread: 0,
        color: egui::Color32::from_black_alpha(if is_dark() { 100 } else { 36 }),
    }
}

/// A floating card: the high surface, a hairline border, rounded corners, and the shadow.
///
/// The caller adds its own padding, because how roomy a card is follows what is inside it.
pub(crate) fn floating() -> egui::Frame {
    egui::Frame::new()
        // The paper itself, lifted. A card that tinted itself upward used to read as a grey sticker
        // on a white page; the hairline and the shadow already say "above", so the fill says
        // nothing at all — which is the quieter thing for it to say.
        .fill(level(Surface::Lowest))
        .stroke(egui::Stroke::new(1.0, border()))
        .corner_radius(radius_md())
        .shadow(shadow())
}

/// A chip: the small capsule used by the title bar, the status strip, and inline badges.
pub(crate) fn chip() -> egui::Frame {
    egui::Frame::new().fill(hover()).corner_radius(radius_sm())
}

/// Paints a floating card straight onto a painter, at the given elevation.
///
/// The helix cards and the busy overlay place their contents themselves (rows on fixed heights,
/// a label written over the border), so they cannot use a `Frame`; this is the same surface as
/// [`floating`] in painter form, with the level named because the busy overlay floats one step
/// higher than a card that answers a key.
pub(crate) fn paint_surface(painter: &egui::Painter, rect: egui::Rect, at: Surface) {
    painter.add(shadow().as_shape(rect, radius_md()));
    painter.rect_filled(rect, radius_md(), level(at));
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
/// How much of the backdrop a band lets through: enough to read as glass, opaque enough that
/// 13 px text keeps its contrast on it.
pub(crate) const VEIL_ALPHA: u8 = 205;

/// The colour of a band the window itself paints (caption, menu bar, tab strip, status strip).
///
/// Opaque normally; a veil once Mica lets the wallpaper through, so the backdrop reads as depth
/// and the text on the band keeps its contrast. One switch decides for every band, which is why
/// the callers never ask whether Mica is on.
pub(crate) fn band() -> egui::Color32 {
    let chrome = super::chrome();
    if super::mica() {
        egui::Color32::from_rgba_unmultiplied(chrome.r(), chrome.g(), chrome.b(), VEIL_ALPHA)
    } else {
        chrome
    }
}
