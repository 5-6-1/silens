//! How often the window changes size, and the count a stall report uses.

/// Count size changes, and report them once a second while `JUST_OPEN_TIMING` is on.
///
/// Resizing is the one thing that makes the swap chain be recreated, and a display driver that
/// faults while doing it is why this number is worth knowing: a drag is a burst of numbers like
/// `resize 47/s`, and a quiet window is `resize 0/s`. The count itself runs always (it is an
/// integer compare): a stall report says how many size changes happened while the frame was late,
/// which is what tells a drag from an idle window.
pub(crate) fn note(app: &mut crate::App, ctx: &egui::Context, native_normal: Option<bool>) {
    let size = ctx.input(|input| input.viewport().inner_rect.map(|rect| rect.size()));
    let Some(size) = size else {
        return;
    };
    let ordinary_size = (size.x, size.y);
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
    let current = ctx.input(|input| {
        let viewport = input.viewport();
        let normal = viewport.maximized == Some(false)
            && viewport.minimized == Some(false)
            && viewport.fullscreen.is_none()
            && native_normal.unwrap_or(true)
            && ordinary_size.0.is_finite()
            && ordinary_size.1.is_finite()
            && ordinary_size.0 >= 320.0
            && ordinary_size.1 >= 240.0;
        let outer = viewport.outer_rect?;
        normal.then_some(super::window_size::WindowState {
            size: [ordinary_size.0, ordinary_size.1],
            position: Some([outer.min.x, outer.min.y]),
        })
    });
    if let Some(state) = app.window_memory.observe(current, closing)
        && (closing || (current.is_some() && changed && due))
    {
        let position = state.position.map(|point| (point[0], point[1]));
        super::window_size::remember((state.size[0], state.size[1]), position);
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
