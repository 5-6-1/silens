//! One headless frame, for tests.

/// Runs one frame against `ctx` and drops the textures it queued.
///
/// Nothing uploads them in a test, and epaint asserts that a `TexturesDelta` was applied before
/// it is dropped, so the deltas cannot simply be left in the returned output. A test that really
/// paints keeps using `Context::run_ui` and clears the deltas after the paint.
pub(crate) fn run(
    ctx: &egui::Context, input: egui::RawInput, body: impl FnMut(&mut egui::Ui),
) -> egui::FullOutput {
    let mut out = ctx.run_ui(input, body);
    out.textures_delta.clear();
    out
}
