//! Handing the CPU's pixels to a window, and telling Windows the picture is valid.

use std::sync::Arc;

use winit::window::Window;

/// A softbuffer surface over our own window.
pub(crate) type Surface = softbuffer::Surface<Arc<Window>, Arc<Window>>;

/// Hand the pixels already computed to the window.
///
/// `RedrawRequested` must end with a present, or Windows keeps the paint pending and asks
/// again immediately — which is a busy loop that never draws.
pub(crate) fn blit(surface: &mut Surface, pixels: &[[u8; 4]]) {
    let Ok(mut buffer) = surface.buffer_mut() else {
        if std::env::var_os("JUST_OPEN_TIMING").is_some() {
            eprintln!("[cpu] blit: no buffer");
        }
        return;
    };
    // The painter writes B, G, R, A; softbuffer wants 0x00RRGGBB.
    for (dst, src) in buffer.iter_mut().zip(pixels.iter()) {
        *dst = (u32::from(src[2]) << 16) | (u32::from(src[1]) << 8) | u32::from(src[0]);
    }
    if let Err(error) = buffer.present()
        && std::env::var_os("JUST_OPEN_TIMING").is_some()
    {
        eprintln!("[cpu] blit: present failed: {error}");
    }
}

/// Declare the window's update region empty.
///
/// Windows re-posts `WM_PAINT` for as long as any part of a window is still invalid, and winit
/// hands each one to the application as a `RedrawRequested` event. A window whose picture has
/// not changed therefore costs a full core doing nothing in particular: this call is what tells
/// the system the pixels are fine as they are.
pub(crate) fn validate_window(window: &Window) {
    #[cfg(target_os = "windows")]
    {
        use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};

        unsafe extern "system" {
            fn ValidateRect(hwnd: *mut std::ffi::c_void, rect: *const std::ffi::c_void) -> i32;
        }
        let Ok(handle) = window.window_handle() else {
            return;
        };
        if let RawWindowHandle::Win32(win32) = handle.as_raw() {
            // SAFETY: the handle belongs to a live window owned by this process, and validating
            // a region touches nothing the caller can observe.
            unsafe {
                ValidateRect(win32.hwnd.get() as *mut std::ffi::c_void, std::ptr::null());
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = window;
    }
}
