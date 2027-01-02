//! Handing the CPU's pixels to a window, and telling Windows the picture is valid.

use std::sync::Arc;

use winit::window::ResizeDirection;
use winit::window::Window;

/// A softbuffer surface over our own window.
pub(crate) type Surface = softbuffer::Surface<Arc<Window>, Arc<Window>>;

/// Hand the pixels already computed to the window.
///
/// `RedrawRequested` must end with a present, or Windows keeps the paint pending and asks
/// again immediately — which is a busy loop that never draws.
pub(crate) fn blit(surface: &mut Surface, pixels: &[[u8; 4]]) {
    let Ok(mut buffer) = surface.buffer_mut() else {
        if std::env::var_os("SILENS_TIMING").is_some() {
            eprintln!("[cpu] blit: no buffer");
        }
        return;
    };
    // The painter writes B, G, R, A; softbuffer wants 0x00RRGGBB.
    for (dst, src) in buffer.iter_mut().zip(pixels.iter()) {
        *dst = (u32::from(src[2]) << 16) | (u32::from(src[1]) << 8) | u32::from(src[0]);
    }
    if crate::software_shell::mem_facts::enabled() {
        crate::software_shell::mem_facts::report(
            "surface",
            &[("buffer_bytes", buffer.len() as u64 * 4)],
        );
    }
    if let Err(error) = buffer.present()
        && std::env::var_os("SILENS_TIMING").is_some()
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

/// The edge under the pointer, when it is close enough to one to mean "resize".
///
/// The CPU window carries no decorations, so Windows has no border of its own to grab: the shell
/// has to notice the grip and start the resize itself (`drag_resize_window`), or a reader can only
/// use the title-bar buttons and never change the size again. The grip is measured in logical
/// pixels, so it keeps the same reach on a scaled display: six physical pixels at 200 % would be
/// three pixels of grab.
pub(crate) fn edge(
    size: (u32, u32), pointer: winit::dpi::PhysicalPosition<f64>, scale: f64,
) -> Option<ResizeDirection> {
    /// How close to the edge counts as the grip, in logical pixels.
    const GRIP: f64 = 6.0;
    let grip = GRIP * scale.max(1.0);
    let (width, height) = (size.0 as f64, size.1 as f64);
    let left = pointer.x >= 0.0 && pointer.x < grip;
    let right = pointer.x > width - grip;
    let top = pointer.y >= 0.0 && pointer.y < grip;
    let bottom = pointer.y > height - grip;
    match (left || right, top || bottom) {
        (true, true) => Some(match (left, top) {
            (true, true) => ResizeDirection::NorthWest,
            (true, false) => ResizeDirection::SouthWest,
            (false, true) => ResizeDirection::NorthEast,
            (false, false) => ResizeDirection::SouthEast,
        }),
        (true, false) => Some(if left { ResizeDirection::West } else { ResizeDirection::East }),
        (false, true) => Some(if top { ResizeDirection::North } else { ResizeDirection::South }),
        (false, false) => None,
    }
}

#[cfg(test)]
mod edge_tests {
    use super::edge;
    use winit::dpi::PhysicalPosition;
    use winit::window::ResizeDirection;

    const SIZE: (u32, u32) = (800, 600);

    fn at(x: f64, y: f64) -> Option<ResizeDirection> {
        edge(SIZE, PhysicalPosition::new(x, y), 1.0)
    }

    #[test]
    fn the_four_corners_resize_both_ways() {
        assert_eq!(at(1.0, 1.0), Some(ResizeDirection::NorthWest));
        assert_eq!(at(799.0, 1.0), Some(ResizeDirection::NorthEast));
        assert_eq!(at(1.0, 599.0), Some(ResizeDirection::SouthWest));
        assert_eq!(at(799.0, 599.0), Some(ResizeDirection::SouthEast));
    }

    #[test]
    fn the_four_edges_resize_one_way() {
        assert_eq!(at(1.0, 300.0), Some(ResizeDirection::West));
        assert_eq!(at(799.0, 300.0), Some(ResizeDirection::East));
        assert_eq!(at(400.0, 1.0), Some(ResizeDirection::North));
        assert_eq!(at(400.0, 599.0), Some(ResizeDirection::South));
    }

    #[test]
    fn the_inside_is_text_and_not_a_grip() {
        assert_eq!(at(400.0, 300.0), None);
        assert_eq!(at(7.0, 300.0), None);
        assert_eq!(at(400.0, 7.0), None);
    }

    #[test]
    fn a_pointer_outside_the_window_is_not_a_grip() {
        assert_eq!(at(-5.0, 300.0), None);
        assert_eq!(at(900.0, 300.0), Some(ResizeDirection::East));
    }

    #[test]
    fn a_scaled_display_keeps_the_same_reach() {
        // 800 logical px wide at 200 %: 1600 physical, and the grip is twelve physical px.
        let scaled = |x: f64| edge((1600, 1200), PhysicalPosition::new(x, 600.0), 2.0);
        assert_eq!(scaled(1589.0), Some(ResizeDirection::East));
        assert_eq!(scaled(1587.0), None);
    }
}
