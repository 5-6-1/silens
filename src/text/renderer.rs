//! Which GPU backend draws the window, and what happens when one cannot.
//!
//! `wgpu` (D3D12) draws the window by default, presenting one frame per vertical blank with two
//! frames in flight — the only configuration that came out of a dragged edge here without
//! freezing the window for seconds.
//!
//! `glow` (OpenGL) can still be asked for by name (`renderer = glow`). It is the backend that froze
//! for 1–3 s per drag on this machine: every present goes through `SwapBuffers` on the UI thread,
//! and inside Windows' modal resize loop that wait starves both painting and input. A D3D12 swap
//! chain can instead error with "Failed to wait for GPU to come idle before reconfiguring the
//! Surface"; that error is logged to `%TEMP%\silens-gpu.log` (see `app::gpu`) rather than ending
//! the process, and the frame after it retries.
//!
//! Neither backend can draw without a display driver: OpenGL above 1.1 comes from the driver
//! itself and Windows has no software OpenGL, and with the driver in a failed state the only
//! wgpu adapter left is WARP, which draws a big window at half a second a frame. That is what
//! the CPU shell is for, and both backends fall back to it.
//!
//! A window cannot be opened twice in one process here (the event loop is created once), which
//! is why the fallback is a relaunch and not a second `run_native` call.

use crate::settings::Settings;

use std::sync::atomic::{AtomicBool, Ordering};

/// Whether this launch ended up on a software adapter (WARP). It can still draw, but filling a
/// big window costs the CPU, so the window is drawn at fewer pixels per point.
static SOFTWARE: AtomicBool = AtomicBool::new(false);

/// True when the CPU is drawing the pixels.
pub(crate) fn on_software() -> bool {
    SOFTWARE.load(Ordering::Relaxed)
}

/// The backend this launch should try: `JUST_OPEN_RENDERER` wins over the settings file.
pub(crate) fn chosen(settings: &Settings) -> eframe::Renderer {
    let asked = std::env::var("JUST_OPEN_RENDERER").unwrap_or_else(|_| settings.renderer.clone());
    match asked.trim().to_ascii_lowercase().as_str() {
        "glow" => eframe::Renderer::Glow,
        _ => eframe::Renderer::Wgpu,
    }
}

/// Whether a launch failure is "no drawing context", which is what a dead display driver causes.
pub(crate) fn no_context(error: &eframe::Error) -> bool {
    says_no_context(&format!("{error:?}"))
}

/// The words a launch failure uses when the reason is "this machine cannot give me a surface".
fn says_no_context(report: &str) -> bool {
    let text = report.to_ascii_lowercase();
    ["opengl", "paintererror", "gl context", "no suitable adapter", "no adapter"]
        .iter()
        .any(|needle| text.contains(needle))
}

/// Whether this launch may still try the CPU shell when no GPU window can start.
///
/// Only when the reader has not picked one and nothing in the environment asked for this one:
/// a hard choice is a choice, and a relaunch loop would be worse than a clear message.
pub(crate) fn may_paint_on_cpu(settings: &Settings) -> bool {
    // `JUST_OPEN_FALLBACK` marks the child of a fallback: it must not fall back again, or a
    // settings file that cannot be written would turn this into a relaunch loop.
    std::env::var_os("JUST_OPEN_FALLBACK").is_none()
        && std::env::var_os("JUST_OPEN_RENDERER").is_none()
        && settings.renderer.trim() == "auto"
}

/// Start this program again with `extra` added to its arguments.
pub(crate) fn relaunch_with(extra: &[&str]) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|error| error.to_string())?;
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    std::process::Command::new(exe)
        .args(extra.iter().map(std::ffi::OsString::from))
        .args(args)
        .env("JUST_OPEN_FALLBACK", "1")
        .env("JUST_OPEN_CPU_FALLBACK", "1")
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

/// Whether this launch is the child of a switch to the CPU shell, which must not switch again.
pub(crate) fn cpu_fallback_child() -> bool {
    std::env::var_os("JUST_OPEN_CPU_FALLBACK").is_some()
}

/// Open the window the settings ask for, and fall back as far as it must.
///
/// Three outcomes in order of preference: the GPU window the settings name; the CPU shell when
/// the only adapter is a software one (a display driver that failed to start) or when the reader
/// asked for it; and, if the window cannot start at all, the other GPU backend.
pub(crate) fn open(app: crate::App) -> eframe::Result<()> {
    use crate::app;

    let mut app = app;
    // The window opens hidden: the first frame is the expensive one on a big file (fonts, the
    // first rows of syntax, the wrap index), and a reader who watched it arrive would see an
    // empty white window for a moment. `frame::ui` shows it as soon as something is painted.
    app.hidden_until_painted = true;

    // Which window to open. `--software` and `renderer = software` paint on the CPU by hand;
    // `auto` follows what the last launch found, so a machine whose only adapter is the software
    // one opens the CPU shell instead of a window that takes 477 ms a frame. Slower than a GPU,
    // faster than WARP, and it needs no driver at all.
    //
    // `JUST_OPEN_RENDERER` outranks the settings file in every respect, including this one: it is
    // how a single launch is compared against another, and a settings file that says `software`
    // must not silently turn that comparison into the CPU shell it was trying to escape.
    let forced =
        std::env::var("JUST_OPEN_RENDERER").ok().map(|asked| asked.trim().to_ascii_lowercase());
    let asked_cpu = std::env::args().any(|argument| argument == "--software")
        || forced.as_deref() == Some("software");
    let cpu = match forced.as_deref() {
        Some("software") => true,
        Some("glow" | "wgpu") => false,
        _ => match app.settings.renderer.as_str() {
            "software" => true,
            "glow" | "wgpu" => false,
            _ => app.settings.software_adapter,
        },
    };
    if asked_cpu || cpu {
        return crate::software_shell::run(app)
            .map_err(|reason| eframe::Error::AppCreation(Box::new(std::io::Error::other(reason))));
    }

    // Read before the app moves into the closure: a failed launch may still paint on the CPU.
    let may_paint_on_cpu = may_paint_on_cpu(&app.settings);
    // Set inside the closure when it finds a software adapter, read here after the window is
    // gone: a window cannot be opened twice in one process, so the CPU shell is a relaunch.
    let swapped = std::sync::Arc::new(AtomicBool::new(false));
    let swap = swapped.clone();
    let result = eframe::run_native(
        "silens",
        native_options(&app.settings),
        Box::new(move |cc| {
            crate::theme::apply(&cc.egui_ctx);
            app::fonts::install_fonts(&cc.egui_ctx, app::fonts::chosen_face().as_deref());
            // A swap chain cannot be reconfigured while an image is still in flight, and wgpu's
            // default answer to that is a panic that took the window down in the middle of a
            // drag ("Failed to wait for GPU to come idle before reconfiguring the Surface").
            // Capturing the error makes it a log line: the next frame configures again.
            if let Some(state) = cc.wgpu_render_state.as_ref() {
                state.device.on_uncaptured_error(std::sync::Arc::new(|error| {
                    crate::app::gpu::record(&format!("{error}"));
                }));
            }
            // Markdown images go through egui's image loaders; without this call every
            // `![](…)` stays blank no matter what the renderer asks for.
            egui_extras::install_image_loaders(&cc.egui_ctx);
            // `data:` addresses carry their own bytes; the loaders above leave those alone.
            cc.egui_ctx.add_bytes_loader(std::sync::Arc::new(crate::text::data_images::DataImages));
            let mut app = app;
            // The verdict about the adapter is worth keeping: the next launch can go straight to
            // the CPU shell instead of opening a WARP window first.
            let software = on_software();
            if software != app.settings.software_adapter {
                app.settings.software_adapter = software;
                app.settings.save();
            }
            if software && app.settings.renderer == "auto" && !cpu_fallback_child() {
                swap.store(true, Ordering::SeqCst);
                return Err(Box::<dyn std::error::Error + Send + Sync>::from(
                    "software adapter: switching to the CPU shell",
                ));
            }
            if software {
                app.notice_info(crate::i18n::t("notice-software-render"));
            }
            Ok(Box::new(app) as Box<dyn eframe::App>)
        }),
    );
    let Err(error) = &result else {
        return result;
    };
    // The window above opened on a software adapter: close it and paint on the CPU instead.
    if swapped.load(Ordering::SeqCst) {
        match relaunch_with(&["--software"]) {
            Ok(()) => {
                eprintln!("no usable GPU driver; reopened with CPU drawing (no GPU driver needed)");
                return Ok(());
            }
            Err(reason) => eprintln!("switching to CPU drawing failed: {reason}"),
        }
    }
    if may_paint_on_cpu && no_context(error) {
        match relaunch_with(&["--software"]) {
            Ok(()) => {
                eprintln!(
                    "this backend cannot open a window; reopened with CPU drawing (no GPU driver needed)"
                );
                return Ok(());
            }
            Err(reason) => eprintln!("switching to CPU drawing failed: {reason}"),
        }
    }
    crate::app::startup::explain_launch_failure(error);
    result
}

/// The window and taskbar icon: the bundled 256 px mark, decoded into the pixels egui wants.
fn app_icon() -> egui::IconData {
    let icon = image::load_from_memory(include_bytes!("../../assets/icon-256.png"))
        .expect("the embedded app icon decodes")
        .to_rgba8();
    let (width, height) = icon.dimensions();
    egui::IconData { rgba: icon.into_raw(), width, height }
}

/// The window options, with the backend and a wgpu setup that will take the software device.
pub(crate) fn native_options(settings: &Settings) -> eframe::NativeOptions {
    // One present per vertical blank, which is what the other editor on this machine asks for and
    // the only configuration that survives a dragged window edge here (a queue that presents as
    // fast as it can is not what a driver in a failed state needs). `JUST_OPEN_PRESENT=novsync`
    // measures the other one.
    let unthrottled = std::env::var("JUST_OPEN_PRESENT").is_ok_and(|asked| asked == "novsync");
    // A present that waits for a vertical blank runs inside the message loop Windows owns while
    // the reader drags a window edge. If the compositor is waiting for that resize to finish, the
    // wait is a deadlock, and it shows up as a freeze of a second or two in the middle of a drag —
    // the frame handed over one blank later costs 16 ms, the freeze costs two seconds.
    // `JUST_OPEN_VSYNC=on` asks for the wait back.
    let vsync = std::env::var_os("JUST_OPEN_VSYNC").is_some_and(|asked| asked == "on");
    let mut options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(crate::app::startup::startup_size())
            .with_min_inner_size([520.0, 340.0])
            // No title bar of Windows': the window draws its own, and a decorated window would
            // resize through DWM's path instead of our own present.
            .with_decorations(false)
            // Shown by the first painted frame, not before it (see `open`).
            .with_visible(false)
            // Mica needs the desktop to show through what the window does not paint; without
            // this the bands would be drawn over an opaque swap chain.
            .with_transparent(settings.mica)
            .with_title("Silens")
            .with_icon(app_icon()),
        renderer: chosen(settings),
        ..Default::default()
    };
    options.glow_options.vsync = vsync;
    if options.renderer != eframe::Renderer::Wgpu {
        return options;
    }
    let mut wgpu = eframe::WgpuConfiguration::default();
    // The same surface the other editor on this machine asks for: vsynced, and two frames in flight.
    //
    // A queue that presents as fast as it can is not what a display driver in a failed state
    // wants, and the frame it buys back is invisible next to a 16 ms frame budget. One frame of
    // latency with vsync also means DXGI reconfigures a swap chain whose presented image has
    // already retired; the validation panic this used to cause
    // ("Failed to wait for GPU to come idle before reconfiguring the Surface") is logged now
    // instead of ending the process (see `app::gpu`), and the unthrottled mode is still one
    // environment variable away when it has to be measured (`JUST_OPEN_PRESENT`).
    let present_mode = if unthrottled {
        eframe::wgpu::PresentMode::AutoNoVsync
    } else {
        eframe::wgpu::PresentMode::AutoVsync
    };
    // Two frames may be in flight, not one. One frame is the tighter queue, and on this machine it
    // put the window UI thread inside DXGI's "wait for the GPU to come idle" whenever a dragged
    // edge asked for a new swap chain: `Surface::configure` blocked for one to three seconds
    // (`%TEMP%\silens-gpu.log`). A second frame gives that wait something to retire.
    // `JUST_OPEN_LATENCY=<n>` measures a wider queue without a rebuild.
    let latency = std::env::var("JUST_OPEN_LATENCY")
        .ok()
        .and_then(|asked| asked.trim().parse::<u32>().ok())
        .unwrap_or(2)
        .max(1);
    wgpu.surface = eframe::egui_wgpu::SurfaceConfig {
        present_mode,
        desired_maximum_frame_latency: Some(latency),
    };
    if let eframe::egui_wgpu::WgpuSetup::CreateNew(setup) = &mut wgpu.wgpu_setup {
        setup.native_adapter_selector = Some(std::sync::Arc::new(any_working_adapter));
    }
    eframe::NativeOptions { wgpu_options: wgpu, ..options }
}

/// Pick an adapter that can present to the surface, hardware first and the software one after.
///
/// wgpu's own choice asks for a high-performance adapter and would rather fail than fall back;
/// with a display driver in a failed state the only adapter left is WARP, which draws — slowly,
/// but it opens the file.
fn any_working_adapter(
    adapters: &[eframe::wgpu::Adapter], surface: Option<&eframe::wgpu::Surface<'_>>,
) -> Result<eframe::wgpu::Adapter, String> {
    if std::env::var_os("JUST_OPEN_TIMING").is_some() {
        for adapter in adapters {
            let info = adapter.get_info();
            eprintln!("[gpu] {:?} {} {:?}", info.device_type, info.name, info.backend);
        }
    }
    let usable = adapters
        .iter()
        .filter(|adapter| surface.is_none_or(|surface| adapter.is_surface_supported(surface)))
        .max_by_key(|adapter| match adapter.get_info().device_type {
            eframe::wgpu::DeviceType::DiscreteGpu => 3,
            eframe::wgpu::DeviceType::IntegratedGpu => 2,
            eframe::wgpu::DeviceType::VirtualGpu => 1,
            eframe::wgpu::DeviceType::Cpu => 0,
            eframe::wgpu::DeviceType::Other => 0,
        });
    let chosen = usable.cloned();
    SOFTWARE.store(
        chosen
            .as_ref()
            .is_some_and(|adapter| adapter.get_info().device_type == eframe::wgpu::DeviceType::Cpu),
        Ordering::Relaxed,
    );
    chosen.ok_or_else(|| "this machine has no adapter that can draw a window".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_gl_context_is_the_shape_we_fall_back_from() {
        assert!(says_no_context(r#"OpenGL(PainterError("egui_glow requires opengl 2.0+. "))"#));
        assert!(says_no_context(
            "cannot create an OpenGL context: the GPU driver or the current display output does not support OpenGL 2.0 or later."
        ));
        assert!(!says_no_context("IO(Os { code: 2, kind: NotFound })"));
    }

    #[test]
    fn a_reader_who_named_a_backend_is_not_second_guessed() {
        let mut settings = Settings::default();
        // `auto` is D3D12 with two frames in flight: the configuration that survived a dragged
        // window edge here (OpenGL presented through `SwapBuffers` on the UI thread and froze).
        assert_eq!(chosen(&settings), eframe::Renderer::Wgpu, "auto draws through D3D12");
        assert!(may_paint_on_cpu(&settings), "auto may still paint on the CPU");
        settings.renderer = "glow".to_owned();
        assert_eq!(chosen(&settings), eframe::Renderer::Glow);
        assert!(!may_paint_on_cpu(&settings), "a hard choice is a choice");
        settings.renderer = "wgpu".to_owned();
        assert_eq!(chosen(&settings), eframe::Renderer::Wgpu);
        assert!(!may_paint_on_cpu(&settings), "wgpu was asked for by name");
    }

    #[test]
    fn the_app_icon_is_the_bundled_transparent_mark() {
        let icon = app_icon();
        assert_eq!((icon.width, icon.height), (256, 256));
        assert_eq!(icon.rgba.len(), 256 * 256 * 4);
        assert_eq!(icon.rgba[3], 0, "the corners stay transparent");
    }
}
