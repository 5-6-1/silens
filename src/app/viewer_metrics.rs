//! Real font metrics for placing the caret, the selection edge, and search bands.
//!
//! The viewer draws text with egui's galley, which knows the true width of every glyph, but
//! it used to *place* the caret by multiplying a character count by `font_size * 0.6`. That
//! estimate is wrong for anything but pure ASCII monospace — on a Chinese line the caret
//! drifted about 15%, which is exactly what the reader saw. Measuring the prefix instead
//! costs one layout of one line, and removes the guess.

use egui::{Color32, FontId, Ui};

/// Width, in points, of `text` rendered with `font`.
pub(crate) fn width(ui: &Ui, text: &str, font: &FontId) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    ui.ctx().fonts_mut(|fonts| {
        // The colour does not matter: layout only needs the metrics.
        fonts.layout_no_wrap(text.to_owned(), font.clone(), Color32::PLACEHOLDER).size().x
    })
}
