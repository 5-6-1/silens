//! The CPU shell's window, and the taskbar icon it shares with the GPU shells.

use std::sync::Arc;

use winit::window::Window;

/// Create the software shell's window. `None` means the error has been reported and the loop
/// should stop.
pub(crate) fn open(event_loop: &winit::event_loop::ActiveEventLoop) -> Option<Arc<Window>> {
    let mut attributes = Window::default_attributes()
        .with_title("Silens")
        .with_decorations(false)
        // Shown at once, unlike the GPU shells. A hidden window is not painted on Windows:
        // its redraw requests are dropped, so "hide it until the first frame arrives" would
        // wait for a frame that can never come. The CPU paints a screenful in a few
        // milliseconds, so there is no empty window to spare the reader anyway.
        .with_visible(true)
        .with_min_inner_size(winit::dpi::LogicalSize::new(520.0, 340.0))
        .with_inner_size({
            let size = crate::app::startup::startup_size();
            winit::dpi::LogicalSize::new(size[0], size[1])
        });
    // The CPU shell creates its window directly, so the taskbar icon registered for the GPU
    // shells through eframe has to be attached here as well; without it Windows shows its
    // generic application icon.
    let icon = crate::text::renderer::app_icon();
    if let Ok(icon) = winit::window::Icon::from_rgba(icon.rgba, icon.width, icon.height) {
        attributes = attributes.with_window_icon(Some(icon));
    }
    let window = match event_loop.create_window(attributes) {
        Ok(window) => Arc::new(window),
        Err(error) => {
            crate::i18n::say("shell-no-window", error.to_string());
            return None;
        }
    };
    // The window is frameless on this path too, so the resize borders are ours to declare.
    if let Ok(handle) = winit::raw_window_handle::HasWindowHandle::window_handle(window.as_ref())
        && let winit::raw_window_handle::RawWindowHandle::Win32(win32) = handle.as_raw()
    {
        crate::text::window_edges::install(win32.hwnd.get());
    }
    Some(window)
}
