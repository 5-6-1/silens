//! A window painted by the CPU.
//!
//! Windows has no OpenGL 2.0 software fallback and only a slow D3D12 one (WARP), so a machine
//! whose display driver cannot start can still open a window and then not use it: one screenful
//! of this viewer costs 477 ms there (measured with `JUST_OPEN_FRAMES`), because WARP charges
//! about 150 ms per physical megapixel. The same screenful painted by the CPU costs ~5 ms — see
//! the ignored test `cpu_paint_cost`, which paints the real viewer through the same crate.
//!
//! So the app has a second shell: same `App`, same `frame_body`, same everything, but the pixels
//! come from `hdrshot-egui-backend` and go to the window through `softbuffer`. It is the default
//! (`renderer = auto`), chosen with `--software` or `renderer = software`: a GPU present can block
//! for a second or more inside Windows' resize loop, while this shell follows a dragged edge
//! smoothly. `renderer = wgpu` and `renderer = glow` still open a GPU window.

use std::num::NonZeroU32;
use std::sync::Arc;

use egui_software_backend::{BufferMutRef, ColorFieldOrder, EguiSoftwareRender};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

/// Open the window in CPU mode. Blocks until the window closes.
pub(crate) fn run(app: crate::App) -> Result<(), String> {
    let event_loop = EventLoop::new().map_err(|error| format!("{error}"))?;
    let mut shell = Shell::new(app);
    event_loop.run_app(&mut shell).map_err(|error| format!("{error}"))
}

struct Shell {
    app: crate::App,
    ctx: egui::Context,
    state: Option<egui_winit::State>,
    window: Option<Arc<Window>>,
    surface: Option<crate::software_present::Surface>,
    paint: EguiSoftwareRender,
    pixels: Vec<[u8; 4]>,
    size: (u32, u32),
    /// When to paint next. egui says how long it can wait; the control server has no way to wake
    /// a winit loop, so this is also the poll interval for commands that arrive from outside.
    repaint_at: Option<std::time::Instant>,
    /// Where the pointer was, in physical pixels of the window.
    pointer: winit::dpi::PhysicalPosition<f64>,
}

impl Shell {
    fn new(app: crate::App) -> Self {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx);
        crate::app::fonts::install_fonts(&ctx, crate::app::fonts::chosen_face().as_deref());
        egui_extras::install_image_loaders(&ctx);
        Self {
            app,
            ctx,
            state: None,
            window: None,
            surface: None,
            paint: EguiSoftwareRender::new(ColorFieldOrder::Bgra),
            pixels: Vec::new(),
            size: (0, 0),
            repaint_at: None,
            pointer: winit::dpi::PhysicalPosition::new(-1.0, -1.0),
        }
    }

    /// Run one frame and hand the pixels to the window.
    fn paint(&mut self, event_loop: &ActiveEventLoop) {
        if std::env::var_os("JUST_OPEN_TIMING").is_some() {
            static PAINTS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
            let start = START.get_or_init(std::time::Instant::now);
            let count = PAINTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
            if count.is_multiple_of(100) {
                eprintln!("[cpu] {count} paints in {:.1} s", start.elapsed().as_secs_f32());
            }
        }
        let (Some(window), Some(state)) = (self.window.clone(), self.state.as_mut()) else {
            // A paint that arrives before the window is remembered must not be the last one: the
            // picture would never appear, and a hidden window would look like a failure to open.
            if let Some(window) = self.window.clone() {
                window.request_redraw();
            } else {
                self.repaint_at = Some(std::time::Instant::now());
            }
            return;
        };
        let size = window.inner_size();
        let (width, height) = (size.width.max(1), size.height.max(1));
        if self.size != (width, height) {
            self.size = (width, height);
            self.pixels = vec![[0u8; 4]; (width as usize) * (height as usize)];
            if let Some(surface) = self.surface.as_mut()
                && let (Some(w), Some(h)) = (NonZeroU32::new(width), NonZeroU32::new(height))
            {
                let _ = surface.resize(w, h);
            }
            self.app.render = None;
        }

        let input = state.take_egui_input(&window);
        let ctx = self.ctx.clone();
        let started = std::time::Instant::now();
        // The same frame clock eframe's loop runs, so `JUST_OPEN_FRAMES` measures this shell too.
        self.app.frames.begin();
        let mut out = ctx.run_ui(input, |ui| self.app.frame_body(ui));
        self.app.frame_ms = started.elapsed().as_secs_f32() * 1000.0;
        self.app.frames.end();
        crate::app::viewport_watch::note(&mut self.app, &ctx);
        state.handle_platform_output(&window, out.platform_output.clone());
        // The window has no decorations, so the title bar the reader sees is drawn by egui and
        // its buttons arrive as viewport commands. eframe would carry them out; here it is us.
        let commands = out
            .viewport_output
            .get(&egui::ViewportId::ROOT)
            .map(|output| output.commands.as_slice())
            .unwrap_or_default();
        for command in commands {
            match command {
                egui::ViewportCommand::Close => {
                    event_loop.exit();
                    return;
                }
                egui::ViewportCommand::StartDrag => {
                    let _ = window.drag_window();
                }
                egui::ViewportCommand::Minimized(minimized) => window.set_minimized(*minimized),
                egui::ViewportCommand::Maximized(maximized) => window.set_maximized(*maximized),
                egui::ViewportCommand::InnerSize(size) => {
                    let _ = window.request_inner_size(winit::dpi::LogicalSize::new(size.x, size.y));
                }
                egui::ViewportCommand::Title(title) => window.set_title(title),
                _ => {}
            }
        }
        // egui's own answer to "when do you need me next". A zero delay keeps the loop hot for an
        // animation; anything longer becomes a timer, with a floor so commands still arrive.
        let delay = out
            .viewport_output
            .get(&egui::ViewportId::ROOT)
            .map(|output| output.repaint_delay)
            .unwrap_or(std::time::Duration::MAX);
        self.repaint_at = if delay.is_zero() {
            Some(std::time::Instant::now())
        } else {
            let capped = delay.min(std::time::Duration::from_millis(250));
            Some(std::time::Instant::now() + capped)
        };

        let primitives = ctx.tessellate(out.shapes, out.pixels_per_point);
        if std::env::var_os("JUST_OPEN_SHAPES").is_some() {
            // A reader saw small hollow boxes that nobody could name. With this on, every mesh
            // shaped like one is written down with its place, so the next sighting has an owner.
            for clipped in &primitives {
                let egui::epaint::Primitive::Mesh(mesh) = &clipped.primitive else {
                    continue;
                };
                let (mut min, mut max) =
                    (egui::pos2(f32::MAX, f32::MAX), egui::pos2(f32::MIN, f32::MIN));
                for vertex in &mesh.vertices {
                    min = min.min(vertex.pos);
                    max = max.max(vertex.pos);
                }
                let size = max - min;
                if (5.0..24.0).contains(&size.x) && (12.0..34.0).contains(&size.y) {
                    eprintln!(
                        "[shape] {:?} at ({:.0}, {:.0}) size ({:.0}, {:.0})",
                        mesh.texture_id, min.x, min.y, size.x, size.y
                    );
                }
            }
        }
        let mut target = BufferMutRef::new(&mut self.pixels, width as usize, height as usize);
        self.paint.render(&mut target, &primitives, &out.textures_delta, out.pixels_per_point);
        // The backend has now uploaded every texture it was handed, so the delta must be emptied:
        // epaint asserts on a non-empty one when it drops (a debug build panics outright), and the
        // next frame would otherwise re-upload textures that are already there.
        out.textures_delta.clear();

        if let Some(surface) = self.surface.as_mut() {
            crate::software_present::blit(surface, &self.pixels);
        }
        // The first blit is the moment there is something to show; until then the window stayed
        // hidden (see `resumed`).
        if std::mem::take(&mut self.app.hidden_until_painted)
            && let Some(window) = self.window.as_ref()
        {
            window.set_visible(true);
        }
    }
}

impl ApplicationHandler for Shell {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attributes = Window::default_attributes()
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
        let window = match event_loop.create_window(attributes) {
            Ok(window) => Arc::new(window),
            Err(error) => {
                crate::i18n::say("shell-no-window", error.to_string());
                event_loop.exit();
                return;
            }
        };
        // The window is frameless on this path too, so the resize borders are ours to declare.
        if let Ok(handle) =
            winit::raw_window_handle::HasWindowHandle::window_handle(window.as_ref())
            && let winit::raw_window_handle::RawWindowHandle::Win32(win32) = handle.as_raw()
        {
            crate::text::window_edges::install(win32.hwnd.get());
        }
        let ok = softbuffer::Context::new(window.clone())
            .and_then(|context| softbuffer::Surface::new(&context, window.clone()));
        match ok {
            Ok(surface) => self.surface = Some(surface),
            Err(error) => {
                crate::i18n::say("shell-no-surface", error.to_string());
                event_loop.exit();
                return;
            }
        }
        self.state = Some(egui_winit::State::new(
            self.ctx.clone(),
            egui::ViewportId::ROOT,
            window.as_ref(),
            Some(window.scale_factor() as f32),
            None,
            None,
        ));
        // Remember the window BEFORE asking for the first paint: the redraw event can arrive
        // inside this same iteration, and a paint that finds no window paints nothing and asks
        // for nothing — a hidden window that never appears.
        self.window = Some(window);
        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(window) = self.window.clone() else { return };
        // The window carries no decorations, so Windows has no border to grab and would hand every
        // press to the text underneath. A press on the grip starts the resize instead, and never
        // reaches egui: a grip click must not also become a selection or a caret move.
        if let WindowEvent::CursorMoved { position, .. } = &event {
            self.pointer = *position;
        }
        if matches!(
            event,
            WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Left, .. }
        ) {
            let size = window.inner_size();
            if let Some(direction) = crate::software_present::edge(
                (size.width, size.height),
                self.pointer,
                window.scale_factor(),
            ) {
                let _ = window.drag_resize_window(direction);
                return;
            }
        }
        if let Some(state) = self.state.as_mut() {
            let response = state.on_window_event(&window, &event);
            // A paint that asks for a repaint must not ask for another paint directly: egui
            // says "repaint" for the redraw event itself, and following that turns the loop
            // into a spin that never reaches the next frame.
            if response.repaint && !matches!(event, WindowEvent::RedrawRequested) {
                self.repaint_at = Some(std::time::Instant::now());
            }
        }
        // Anything the reader does must land in a fresh frame: presenting the last one is fine
        // while nothing happens, but after a click it would show the picture from before it.
        if matches!(
            event,
            WindowEvent::MouseInput { .. }
                | WindowEvent::CursorMoved { .. }
                | WindowEvent::MouseWheel { .. }
                | WindowEvent::KeyboardInput { .. }
                | WindowEvent::ModifiersChanged(_)
                | WindowEvent::Ime(_)
        ) {
            self.repaint_at = Some(std::time::Instant::now());
        }
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => {
                // A paint invalidates the window on some paths, which asks for another paint. Only
                // the timer may start one, or the loop spins at 100% CPU doing the same frame.
                let due = self.repaint_at.is_none_or(|at| at <= std::time::Instant::now());
                if due {
                    self.repaint_at = None;
                    self.paint(event_loop);
                } else {
                    // Nothing new to show. Declaring the update region empty is what ends the
                    // paint loop: Windows keeps posting WM_PAINT while a region stays dirty,
                    // and winit turns every one of them into an event — tens of thousands a
                    // second, for a window whose picture has not changed.
                    crate::software_present::validate_window(&window);
                }
            }
            WindowEvent::Resized(size) => {
                if let Some(surface) = self.surface.as_mut()
                    && let (Some(w), Some(h)) =
                        (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
                {
                    let _ = surface.resize(w, h);
                }
                window.request_redraw();
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        // A window that has never been painted must keep asking: it stays hidden until the first
        // blit, so nothing else would show the reader that the program opened at all.
        if self.app.hidden_until_painted
            && let Some(window) = self.window.clone()
        {
            window.request_redraw();
            self.repaint_at = Some(std::time::Instant::now());
        }
        // Paint when the frame asked for it, never in a spin: an idle window costs no CPU beyond
        // the command poll above.
        let due = self.repaint_at.is_some_and(|at| at <= std::time::Instant::now());
        if due && let Some(window) = self.window.clone() {
            self.repaint_at = None;
            window.request_redraw();
        }
        if let Some(at) = self.repaint_at {
            _event_loop.set_control_flow(winit::event_loop::ControlFlow::WaitUntil(at));
        } else {
            _event_loop.set_control_flow(winit::event_loop::ControlFlow::Wait);
        }
    }
}
