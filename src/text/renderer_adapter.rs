//! Which wgpu adapter, and through which backend, draws the window.
//!
//! wgpu offers every backend's adapter for the same card (Vulkan, D3D12 and OpenGL on the Windows
//! machine this was measured on). The picker prefers D3D12 among equally capable devices: it is
//! the one present path that pulls the window through a live edge drag without a one-second pause.
//! Vulkan and OpenGL (both under `wgpu`, not only the `glow` renderer) blocked about 900 ms inside
//! `Present`, whereas D3D12's present returned in 55–145 ms and kept the UI drawing. A
//! `WGPU_BACKEND=…` environment variable still limits which adapters wgpu offers, for measuring
//! one backend against another.

use std::sync::atomic::{AtomicBool, Ordering};

/// Whether this launch ended up on a software adapter (WARP). It can still draw, but filling a
/// big window costs the CPU, so the window is drawn at fewer pixels per point.
static SOFTWARE: AtomicBool = AtomicBool::new(false);

/// True when the CPU is drawing the pixels.
pub(crate) fn on_software() -> bool {
    SOFTWARE.load(Ordering::Relaxed)
}

/// Pick an adapter that can present to the surface, hardware first and the software one after.
///
/// wgpu's own choice asks for a high-performance adapter and would rather fail than fall back;
/// with a display driver in a failed state the only adapter left is WARP, which draws — slowly,
/// but it opens the file.
pub(crate) fn any_working_adapter(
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
        .max_by_key(|adapter| {
            let info = adapter.get_info();
            let device = match info.device_type {
                eframe::wgpu::DeviceType::DiscreteGpu => 3,
                eframe::wgpu::DeviceType::IntegratedGpu => 2,
                eframe::wgpu::DeviceType::VirtualGpu => 1,
                eframe::wgpu::DeviceType::Cpu => 0,
                eframe::wgpu::DeviceType::Other => 0,
            };
            let backend = match info.backend {
                eframe::wgpu::Backend::Dx12 => 3,
                eframe::wgpu::Backend::Vulkan => 2,
                eframe::wgpu::Backend::Gl => 1,
                _ => 0,
            };
            (device, backend)
        });
    let chosen = usable.cloned();
    if std::env::var_os("JUST_OPEN_TIMING").is_some()
        && let Some(adapter) = chosen.as_ref()
    {
        let info = adapter.get_info();
        eprintln!("[gpu] chosen: {} {:?}", info.name, info.backend);
    }
    SOFTWARE.store(
        chosen
            .as_ref()
            .is_some_and(|adapter| adapter.get_info().device_type == eframe::wgpu::DeviceType::Cpu),
        Ordering::Relaxed,
    );
    chosen.ok_or_else(|| "this machine has no adapter that can draw a window".to_owned())
}
