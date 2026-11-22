//! Mica: let the Windows 11 desktop backdrop show through the window's own bands.
//!
//! Design A, the one Notepad and Explorer use: the page stays the palette's own colour, so the
//! text never sits on a moving wallpaper, and only the chrome (caption, menu bar, tab strip,
//! status strip) lets the backdrop through as a veil. Design B — translucent body too — was
//! rejected: it turns every selection band and caret into a translucent overlay and fights the
//! pixel-exact work in `viewer_caret`.
//!
//! Nothing here is required: when the setting is off, when the build is not Windows 11, or when
//! DWM refuses, `active()` stays false and every band is painted with the opaque palette colour,
//! which is exactly the look before this module existed.

use std::sync::atomic::{AtomicBool, Ordering};

/// Whether DWM accepted the backdrop, i.e. whether the bands may be veils.
static ACTIVE: AtomicBool = AtomicBool::new(false);

/// Whether this launch already asked DWM; the answer cannot change while the window lives.
static TRIED: AtomicBool = AtomicBool::new(false);

/// `DWMWA_SYSTEMBACKDROP_TYPE`, the Windows 11 attribute that names the backdrop.
const DWMWA_SYSTEMBACKDROP_TYPE: u32 = 38;
/// `DWMSBT_MAINWINDOW`: Mica.
const DWMSBT_MAINWINDOW: i32 = 2;
/// `DWMWA_USE_IMMERSIVE_DARK_MODE`, so a Mica window follows the pack's lightness.
const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;

#[repr(C)]
struct Margins {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[cfg(windows)]
#[link(name = "dwmapi")]
unsafe extern "system" {
    fn DwmSetWindowAttribute(
        hwnd: isize, attribute: u32, value: *const core::ffi::c_void, size: u32,
    ) -> i32;
    fn DwmExtendFrameIntoClientArea(hwnd: isize, margins: *const Margins) -> i32;
}

/// Whether the bands should be veils this frame.
pub(crate) fn active() -> bool {
    ACTIVE.load(Ordering::Relaxed)
}

/// Ask DWM for Mica, once. `dark` follows the installed pack.
pub(crate) fn enable(hwnd: isize, dark: bool) {
    if TRIED.swap(true, Ordering::Relaxed) {
        return;
    }
    #[cfg(windows)]
    {
        let backdrop = DWMSBT_MAINWINDOW;
        let immersive = i32::from(dark);
        // The frame must be extended into the client area, or DWM has nowhere to draw the
        // backdrop: a negative margin means "the whole client area".
        let margins = Margins { left: -1, top: -1, right: -1, bottom: -1 };
        // SAFETY: plain Win32 calls with a window handle the caller owns and pointers to locals
        // that outlive the calls.
        unsafe {
            let extended = DwmExtendFrameIntoClientArea(hwnd, &margins);
            let backdrop_set = DwmSetWindowAttribute(
                hwnd,
                DWMWA_SYSTEMBACKDROP_TYPE,
                &backdrop as *const i32 as *const core::ffi::c_void,
                std::mem::size_of::<i32>() as u32,
            );
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE,
                &immersive as *const i32 as *const core::ffi::c_void,
                std::mem::size_of::<i32>() as u32,
            );
            ACTIVE.store(extended >= 0 && backdrop_set >= 0, Ordering::Relaxed);
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (hwnd, dark);
    }
}

/// Forget the answer, so a test (or a relaunch) can ask again.
#[cfg(test)]
pub(crate) fn forget() {
    ACTIVE.store(false, Ordering::Relaxed);
    TRIED.store(false, Ordering::Relaxed);
}

/// Pretend DWM answered, so the veil path can be tested without a window.
#[cfg(test)]
pub(crate) fn pretend(on: bool) {
    ACTIVE.store(on, Ordering::Relaxed);
}
