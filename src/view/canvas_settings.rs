//! The four frame values a hit-test canvas needs from whichever configuration owns the view settings.

/// Implemented by the shell's view settings; the neutral canvas only reads these values.
pub(crate) trait CanvasSettings {
    fn font_size(&self) -> f32;
    fn font(&self) -> egui::FontId;
    fn offset(&self) -> f32;
    fn x_offset(&self) -> f32;
}
