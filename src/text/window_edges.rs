//! The window's own resize borders.
//!
//! A frameless window has no non-client area, so Windows never offers to resize it: the hit test
//! always lands in our client. The platform's resize loop is still the one place where a drag is
//! handled by the window manager rather than by us, and that is the shape this file restores — it
//! answers `WM_NCHITTEST` with `HTLEFT`/`HTBOTTOMRIGHT`/… for the outermost pixels, and then the
//! window manager runs the drag exactly as it would for a decorated window.
//!
//! Why it matters: resizing from inside a frame (a `ViewportCommand::InnerSize` or a
//! `BeginResize` per pixel) made the GL present block for seconds on this machine, and a 40 line
//! eframe program that resizes itself every frame reproduced it. A window manager resize never
//! asks the application to resize itself, so that path is not entered at all.
//!
//! The borders are invisible: nothing is drawn for them, and the window keeps its own title bar.

use std::ffi::c_void;

/// How wide the invisible grip is, in physical pixels at 96 dpi.
const GRIP: i32 = 8;

type Hwnd = *mut c_void;
type Uint = u32;
type Wparam = usize;
type Lparam = isize;
type Lresult = isize;
type SubclassProc =
    Option<unsafe extern "system" fn(Hwnd, Uint, Wparam, Lparam, usize, usize) -> Lresult>;

const WM_NCHITTEST: Uint = 0x0084;
/// Sent when the window manager starts its own loop for an interactive move or resize.
const WM_ENTERSIZEMOVE: Uint = 0x0231;
/// Sent when that loop ends.
const WM_EXITSIZEMOVE: Uint = 0x0232;
const HTLEFT: Lresult = 10;
const HTRIGHT: Lresult = 11;
const HTTOP: Lresult = 12;
const HTTOPLEFT: Lresult = 13;
const HTTOPRIGHT: Lresult = 14;
const HTBOTTOM: Lresult = 15;
const HTBOTTOMLEFT: Lresult = 16;
const HTBOTTOMRIGHT: Lresult = 17;

#[repr(C)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}

#[link(name = "comctl32")]
unsafe extern "system" {
    fn SetWindowSubclass(hwnd: Hwnd, proc_: SubclassProc, id: usize, data: usize) -> i32;
    fn DefSubclassProc(hwnd: Hwnd, msg: Uint, wparam: Wparam, lparam: Lparam) -> Lresult;

}

#[link(name = "user32")]
unsafe extern "system" {
    fn GetClientRect(hwnd: Hwnd, rect: *mut Rect) -> i32;
    fn ClientToScreen(hwnd: Hwnd, point: *mut Point) -> i32;
    fn GetCursorPos(point: *mut Point) -> i32;
    fn IsZoomed(hwnd: Hwnd) -> i32;

    fn GetDpiForWindow(hwnd: Hwnd) -> u32;
}

/// Which border the point is on, if any.
///
/// `size` is the client area in physical pixels and `point` is the cursor in the client's own
/// coordinates, so the arithmetic is the same at any scale once `grip` is scaled.
pub(crate) fn edge(size: (i32, i32), point: (i32, i32), grip: i32) -> Option<Lresult> {
    let (width, height) = size;
    if grip <= 0 || width <= 0 || height <= 0 {
        return None;
    }
    let (x, y) = point;
    let left = x < grip;
    let right = x >= width - grip;
    let top = y < grip;
    let bottom = y >= height - grip;
    // A corner wins over an edge, as it does in a decorated window.
    let hit = match (left, right, top, bottom) {
        (true, _, true, _) => HTTOPLEFT,
        (_, true, true, _) => HTTOPRIGHT,
        (true, _, _, true) => HTBOTTOMLEFT,
        (_, true, _, true) => HTBOTTOMRIGHT,
        (true, ..) => HTLEFT,
        (_, true, ..) => HTRIGHT,
        (_, _, true, _) => HTTOP,
        (_, _, _, true) => HTBOTTOM,
        _ => return None,
    };
    Some(hit)
}

/// The subclass id, unique to this file so another subclass cannot clash with it.
const SUBCLASS_ID: usize = 0x6a6f_6564_6765;

/// Install the border hit test on a window, once.
pub(crate) fn install(hwnd: isize) {
    use std::sync::atomic::{AtomicIsize, Ordering};
    static INSTALLED: AtomicIsize = AtomicIsize::new(0);
    if INSTALLED.swap(hwnd, Ordering::SeqCst) == hwnd {
        return;
    }
    // SAFETY: `hwnd` is the window this process created and is still alive; the subclass procedure
    // lives for the program and passes everything it does not handle to the previous procedure.
    unsafe {
        let installed = SetWindowSubclass(hwnd as Hwnd, Some(border), SUBCLASS_ID, 0);
        if std::env::var_os("JUST_OPEN_EDGES_LOG").is_some() {
            use std::io::Write;
            let path = std::env::temp_dir().join("edges.log");
            if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
                let _ = writeln!(file, "[edges] subclass on {hwnd:#x} -> {installed}");
            }
        }
    }
}

/// Whether the window manager is inside its interactive resize loop right now.
///
/// Windows runs that loop itself: while it lasts, a repaint we merely ask for is not delivered
/// until the loop's next timer, which on this machine showed up as one-frame-per-tick gaps of a
/// second or more. A frame that knows it is being resized can ask for the next one at once.
static RESIZING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether the user is dragging a window edge, as the window manager told us.
pub(crate) fn resizing() -> bool {
    RESIZING.load(std::sync::atomic::Ordering::Relaxed)
}

/// How close to the window's border a drag can begin, in logical pixels.
pub(crate) const REACH: f32 = 12.0;

/// Whether a pointer is within [`REACH`] of a border, where a drag is the next thing it can do.
pub(crate) fn near_edge(pointer: egui::Pos2, rect: egui::Rect) -> bool {
    let left = (pointer.x - rect.left()).abs();
    let right = (rect.right() - pointer.x).abs();
    let top = (pointer.y - rect.top()).abs();
    let bottom = (rect.bottom() - pointer.y).abs();
    left.min(right).min(top).min(bottom) < REACH
}

#[cfg(test)]
mod near_edge_tests {
    use super::{REACH, near_edge};

    fn rect() -> egui::Rect {
        egui::Rect::from_min_max(egui::pos2(100.0, 50.0), egui::pos2(900.0, 650.0))
    }

    #[test]
    fn every_border_is_within_reach() {
        assert!(near_edge(egui::pos2(100.0, 300.0), rect()), "left");
        assert!(near_edge(egui::pos2(900.0, 300.0), rect()), "right");
        assert!(near_edge(egui::pos2(400.0, 50.0), rect()), "top");
        assert!(near_edge(egui::pos2(400.0, 650.0), rect()), "bottom");
    }

    #[test]
    fn a_corner_is_within_reach_from_either_side() {
        assert!(near_edge(egui::pos2(101.0, 51.0), rect()));
        assert!(near_edge(egui::pos2(899.0, 649.0), rect()));
    }

    #[test]
    fn the_middle_of_the_window_is_away_from_every_border() {
        assert!(!near_edge(egui::pos2(500.0, 350.0), rect()));
        assert!(!near_edge(egui::pos2(100.0 + REACH, 350.0), rect()));
    }
}

unsafe extern "system" fn border(
    hwnd: Hwnd, msg: Uint, wparam: Wparam, lparam: Lparam, _id: usize, _data: usize,
) -> Lresult {
    match msg {
        // The window manager enters its own message loop for the drag: remember it, so the frame
        // loop can keep painting instead of waiting for a timer it does not control.
        WM_ENTERSIZEMOVE => {
            RESIZING.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        WM_EXITSIZEMOVE => {
            RESIZING.store(false, std::sync::atomic::Ordering::Relaxed);
        }
        _ => {}
    }
    if msg == WM_NCHITTEST {
        // SAFETY: the calls below only read geometry of a live window and the cursor.
        unsafe {
            if IsZoomed(hwnd) == 0 {
                let mut rect = Rect { left: 0, top: 0, right: 0, bottom: 0 };
                if GetClientRect(hwnd, &mut rect) != 0 {
                    let mut origin = Point { x: 0, y: 0 };
                    if ClientToScreen(hwnd, &mut origin) != 0 {
                        let mut cursor = Point { x: 0, y: 0 };
                        if GetCursorPos(&mut cursor) != 0 {
                            let size = (rect.right - rect.left, rect.bottom - rect.top);
                            let point = (cursor.x - origin.x, cursor.y - origin.y);
                            let scale = GetDpiForWindow(hwnd).max(96) as i32;
                            let grip = GRIP * scale / 96;
                            if let Some(hit) = edge(size, point, grip) {
                                if std::env::var_os("JUST_OPEN_EDGES_LOG").is_some() {
                                    use std::io::Write;
                                    let path = std::env::temp_dir().join("edges.log");
                                    if let Ok(mut file) = std::fs::OpenOptions::new()
                                        .create(true)
                                        .append(true)
                                        .open(path)
                                    {
                                        let _ = writeln!(
                                            file,
                                            "[edges] hit {hit} at {point:?} of {size:?}"
                                        );
                                    }
                                }
                                return hit;
                            }
                        }
                    }
                }
            }
        }
    }
    // SAFETY: everything else belongs to the previous procedure in the chain.
    unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
}

#[cfg(test)]
mod test {
    use super::edge;

    #[test]
    fn a_corner_wins_over_an_edge() {
        let size = (800, 600);
        assert_eq!(edge(size, (2, 2), 8), Some(super::HTTOPLEFT));
        assert_eq!(edge(size, (797, 2), 8), Some(super::HTTOPRIGHT));
        assert_eq!(edge(size, (2, 597), 8), Some(super::HTBOTTOMLEFT));
        assert_eq!(edge(size, (797, 597), 8), Some(super::HTBOTTOMRIGHT));
    }

    #[test]
    fn an_edge_away_from_the_corners_is_that_edge() {
        let size = (800, 600);
        assert_eq!(edge(size, (400, 1), 8), Some(super::HTTOP));
        assert_eq!(edge(size, (400, 598), 8), Some(super::HTBOTTOM));
        assert_eq!(edge(size, (1, 300), 8), Some(super::HTLEFT));
        assert_eq!(edge(size, (798, 300), 8), Some(super::HTRIGHT));
    }

    #[test]
    fn the_middle_of_the_window_is_the_client() {
        assert_eq!(edge((800, 600), (400, 300), 8), None);
    }

    #[test]
    fn the_grip_scales_with_the_display() {
        // At 200 % the reach doubles: 15 px is inside the 16 px grip, 17 px is not.
        assert_eq!(edge((800, 600), (15, 300), 16), Some(super::HTLEFT));
        assert_eq!(edge((800, 600), (17, 300), 16), None);
    }
}
