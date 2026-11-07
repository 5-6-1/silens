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

/// Points to scroll sideways: a trackpad swipe, or shift over a wheel.
///
/// Windows sends horizontal wheel motion as a wheel event whose `delta.x` is set, and egui
/// keeps it there; a shift-wheel arrives as vertical motion that the caller converts.
pub(crate) fn wheel_dx(ui: &egui::Ui) -> f32 {
    let shift = ui.input(|input| input.modifiers.shift);
    ui.input(|input| {
        input
            .raw
            .events
            .iter()
            .filter_map(|event| match event {
                egui::Event::MouseWheel { unit, delta, .. } => {
                    let horizontal = if shift { delta.y } else { delta.x };
                    Some(match unit {
                        egui::MouseWheelUnit::Line => horizontal * 40.0,
                        egui::MouseWheelUnit::Point => horizontal,
                        egui::MouseWheelUnit::Page => horizontal * 400.0,
                    })
                }
                _ => None,
            })
            .sum::<f32>()
    })
}
