//! Which GPU backend draws the window, and what happens when one cannot.
//!
//! `wgpu` is the default, because it is eframe's default too: on Windows it reaches the screen
//! through D3D12, and Windows always keeps a software device (WARP) behind the hardware one, so
//! a display driver that fails to start still leaves a way to draw. `glow` (OpenGL) is the other
//! way round: OpenGL comes from the display driver itself and has no software fallback above
//! 1.1, so it is only tried when wgpu cannot find any adapter at all.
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

/// Whether this launch may still try the other backend.
///
/// Only when the reader has not picked one and nothing in the environment asked for this one:
/// a hard choice is a choice, and a relaunch loop would be worse than a clear message.
pub(crate) fn may_fall_back(settings: &Settings) -> bool {
    // `JUST_OPEN_FALLBACK` marks the child of a fallback: it must not fall back again, or a
    // settings file that cannot be written would turn this into a relaunch loop.
    std::env::var_os("JUST_OPEN_FALLBACK").is_none()
        && std::env::var_os("JUST_OPEN_RENDERER").is_none()
        && chosen(settings) == eframe::Renderer::Wgpu
        && settings.renderer.trim() == "auto"
}

/// Remember `glow` in the settings file, so the next launch does not walk into the same wall.
pub(crate) fn remember_glow() {
    let mut settings = Settings::load();
    settings.renderer = "glow".to_owned();
    settings.save();
}

/// Start this program again with the same arguments and leave; the new process reads the
/// settings file and picks the backend that was just written.
pub(crate) fn relaunch() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|error| error.to_string())?;
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    std::process::Command::new(exe)
        .args(args)
        .env("JUST_OPEN_FALLBACK", "1")
        .spawn()
        .map(|_| ())
        .map_err(|error| error.to_string())
}

/// The window options, with the backend and a wgpu setup that will take the software device.
pub(crate) fn native_options(settings: &Settings) -> eframe::NativeOptions {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(crate::app::startup::startup_size())
            .with_min_inner_size([520.0, 340.0])
            .with_decorations(false)
            .with_title("just-open"),
        renderer: chosen(settings),
        ..Default::default()
    };
    if options.renderer != eframe::Renderer::Wgpu {
        return options;
    }
    let mut wgpu = eframe::WgpuConfiguration::default();
    // Two frames of queue, not one. A window being dragged resizes its swap chain on every
    // frame, and DXGI cannot resize while a presented image is still in flight: one frame of
    // slack leaves nothing to wait on, which is the same reason egui-wgpu gives macOS three
    // drawables while a window is being resized (`configure_surface`, macos-window-resize-
    // jitter-fix). Two is also wgpu's own default and what Chromium asks for.
    // A software adapter (WARP) is what a failed display driver leaves behind, and there a
    // vsynced queue is where milliseconds turn into seconds: nothing is waiting for a display
    // that is already working, so ask for the unthrottled path. `JUST_OPEN_PRESENT` exists to
    // measure the other one.
    let unthrottled = std::env::var("JUST_OPEN_PRESENT").map_or(true, |asked| asked != "vsync");
    wgpu.surface = eframe::egui_wgpu::SurfaceConfig {
        present_mode: if unthrottled {
            eframe::wgpu::PresentMode::AutoNoVsync
        } else {
            eframe::wgpu::PresentMode::AutoVsync
        },
        desired_maximum_frame_latency: Some(if unthrottled { 1 } else { 2 }),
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
    chosen.ok_or_else(|| "这台机器上没有能画窗口的适配器".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_gl_context_is_the_shape_we_fall_back_from() {
        assert!(says_no_context(r#"OpenGL(PainterError("egui_glow requires opengl 2.0+. "))"#));
        assert!(says_no_context(
            "无法创建 OpenGL 上下文：显卡驱动或当前显示输出不支持 OpenGL 2.0 以上。"
        ));
        assert!(!says_no_context("IO(Os { code: 2, kind: NotFound })"));
    }

    #[test]
    fn a_reader_who_named_a_backend_is_not_second_guessed() {
        let mut settings = Settings::default();
        assert_eq!(chosen(&settings), eframe::Renderer::Wgpu, "auto follows eframe: wgpu");
        assert!(may_fall_back(&settings), "auto may still fall back to OpenGL");
        settings.renderer = "wgpu".to_owned();
        assert_eq!(chosen(&settings), eframe::Renderer::Wgpu);
        assert!(!may_fall_back(&settings), "wgpu was asked for by name");
        settings.renderer = "glow".to_owned();
        assert_eq!(chosen(&settings), eframe::Renderer::Glow);
        assert!(!may_fall_back(&settings), "a hard choice is a choice");
    }
}
