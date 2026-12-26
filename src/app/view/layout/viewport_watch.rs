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
    let mut changed = false;
    if app.viewport_size != Some(size) {
        app.viewport_size = Some(size);
        app.resizes += 1;
        app.stalls.moved();
        changed = true;
    }
    // The first frame is the first time the screen is known, so a remembered size that no longer
    // fits it is clamped here: opening a window taller than the display is not a preference.
    if !app.fitted {
        app.fitted = true;
        // The monitor in points, taskbar included: the point is that the window fits the screen,
        // and a window that covers the taskbar is still usable while one taller is not.
        let screen = ctx
            .input(|input| input.viewport().monitor_size)
            .filter(|size| size.x > 0.0 && size.y > 0.0)
            .unwrap_or(egui::vec2(1280.0, 800.0));
        let (max_width, max_height) = (screen.x * 0.94, screen.y * 0.90);
        if size.0 as f32 > max_width || size.1 as f32 > max_height {
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
                (size.0 as f32).min(max_width),
                (size.1 as f32).min(max_height),
            )));
        }
    }
    // Remember the size for the next launch: once a second while it changes, and on the way out.
    // A drag is a burst of sizes, so writing each one would be a file write per frame.
    let now = std::time::Instant::now();
    let due = app.size_written.is_none_or(|at| now.duration_since(at).as_secs_f32() >= 1.0);
    let closing = ctx.input(|input| input.viewport().close_requested());
    let place = ctx.input(|input| {
        let viewport = input.viewport();
        let normal = viewport.minimized != Some(true) && viewport.maximized != Some(true);
        let position = viewport.outer_rect.map(|rect| (rect.min.x, rect.min.y));
        normal.then_some(position)
    });
    if let Some(position) = place
        && ((changed && due) || closing)
    {
        super::window_size::remember((size.0 as f32, size.1 as f32), position);
        app.size_written = Some(now);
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
