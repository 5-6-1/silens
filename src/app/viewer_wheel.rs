//! Wheel decoding for the viewer.
//!
//! It lives apart from the pointer rules because it answers a different question: how far
//! one notch of the wheel should move the view.

/// Points to scroll for the wheel events of this frame.
///
/// The smoothed delta is spread over frames we do not necessarily produce, so most of a
/// notch was silently dropped and the wheel felt dead on a big file. Reading the events
/// applies every notch exactly once, three lines at a time.
pub(crate) fn wheel_delta(ui: &egui::Ui, row_h: f32, viewport_h: f32) -> f32 {
    ui.input(|input| {
        input
            .raw
            .events
            .iter()
            .filter_map(|event| match event {
                egui::Event::MouseWheel { unit, delta, .. } => Some(match unit {
                    egui::MouseWheelUnit::Line => delta.y * row_h * 3.0,
                    egui::MouseWheelUnit::Point => delta.y,
                    egui::MouseWheelUnit::Page => viewport_h * delta.y.signum(),
                }),
                _ => None,
            })
            .sum::<f32>()
    })
}
