//! How often the window changes size, one line a second while `JUST_OPEN_TIMING` is on.

/// Count size changes and report them once a second.
///
/// Resizing is the one thing that makes the swap chain be recreated, and a display driver that
/// faults while doing it is why this number is worth knowing: a drag is a burst of numbers like
/// `resize 47/s`, and a quiet window is `resize 0/s`.
pub(crate) fn note(app: &mut crate::App, ctx: &egui::Context) {
    if std::env::var_os("JUST_OPEN_TIMING").is_none() {
        return;
    }
    let size = ctx.input(|input| input.viewport().inner_rect.map(|rect| rect.size()));
    let Some(size) = size else {
        return;
    };
    let size = (size.x as u32, size.y as u32);
    if app.viewport_size != Some(size) {
        app.viewport_size = Some(size);
        app.resizes += 1;
    }
    let now = std::time::Instant::now();
    let since = *app.resize_since.get_or_insert(now);
    if now.duration_since(since).as_secs_f32() >= 1.0 {
        crate::timing(&format!("resize {}/s", app.resizes));
        app.resizes = 0;
        app.resize_since = Some(now);
    }
}
