//! The three chrome surfaces: the band colour and the levels every floating thing sits on.
//!
//! Old egui `Frame` builders (`floating`, `chip`) and painter helpers were egui-specific and are
//! replaced by the CPUI components that draw cards, chips and shadows in each rewritten view.

use cpui::Color;

/// How much of the backdrop a band lets through: enough to read as glass, opaque enough that
/// 13 px text keeps its contrast on it.
pub(crate) const VEIL_ALPHA: f32 = 205.0 / 255.0;

/// The colour of a band the window itself paints (caption, menu bar, tab strip, status strip).
///
/// Opaque normally; a veil once Mica lets the wallpaper through, so the backdrop reads as depth
/// and the text on the band keeps its contrast. One switch decides for every band, which is why
/// the callers never ask whether Mica is on.
pub(crate) fn band() -> Color {
    let chrome = super::chrome();
    if super::mica() { chrome.alpha(VEIL_ALPHA) } else { chrome }
}
