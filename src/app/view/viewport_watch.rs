//! How often the window changes size, and the count a stall report uses.

/// Count size changes, and report them once a second while `JUST_OPEN_TIMING` is on.
///
/// Resizing is the one thing that makes the swap chain be recreated, and a display driver that
/// faults while doing it is why this number is worth knowing: a drag is a burst of numbers like
/// `resize 47/s`, and a quiet window is `resize 0/s`. The count itself runs always (it is an
/// integer compare): a stall report says how many size changes happened while the frame was late,
/// which is what tells a drag from an idle window.
pub(crate) fn note(app: &mut crate::App, ctx: &egui::Context) {
    let size = ctx.input(|input| input.viewport().inner_rect.map(|rect| rect.size()));
    let Some(size) = size else {
        return;
    };
    let size = (size.x as u32, size.y as u32);
    if app.viewport_size != Some(size) {
        app.viewport_size = Some(size);
        app.resizes += 1;
        app.stalls.moved();
    }
    if std::env::var_os("JUST_OPEN_TIMING").is_none() {
        return;
    }
    let now = std::time::Instant::now();
    let since = *app.resize_since.get_or_insert(now);
    if now.duration_since(since).as_secs_f32() >= 1.0 {
        crate::timing(&format!("resize {}/s", app.resizes));
        app.resizes = 0;
        app.resize_since = Some(now);
    }
}
