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

    fn SetTimer(hwnd: Hwnd, id: usize, millis: u32, callback: *mut c_void) -> usize;
    fn KillTimer(hwnd: Hwnd, id: usize) -> i32;
    fn InvalidateRect(hwnd: Hwnd, rect: *const Rect, erase: i32) -> i32;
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
    THROTTLE.store(std::env::var_os("JUST_OPEN_THROTTLE_PAINT").is_some(), Ordering::Relaxed);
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

unsafe extern "system" fn border(
    hwnd: Hwnd, msg: Uint, wparam: Wparam, lparam: Lparam, _id: usize, _data: usize,
) -> Lresult {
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
    trace(msg, lparam);
    if msg == WM_ENTERSIZEMOVE {
        RESIZING.store(true, Ordering::Relaxed);
        if THROTTLE.load(Ordering::Relaxed) {
            // The window manager is about to send one resize per mouse movement; a paint per timer
            // tick instead keeps the frame rate steady and leaves the message loop free to read
            // the next movement.
            // SAFETY: `hwnd` is the live window this subclass is installed on.
            unsafe {
                SetTimer(hwnd, TIMER_ID, TIMER_MS, std::ptr::null_mut());
            }
        }
    } else if msg == WM_EXITSIZEMOVE {
        RESIZING.store(false, Ordering::Relaxed);
        if THROTTLE.load(Ordering::Relaxed) {
            // Flush the size the drag ended on, or the window would keep the last one it replayed
            // and the app would draw into a viewport that no longer matches the window.
            // SAFETY: the timer was set on this window; killing it late is harmless.
            unsafe {
                KillTimer(hwnd, TIMER_ID);
                let pending = PENDING.lock().ok().and_then(|mut slot| slot.take());
                if let Some(size) = pending {
                    DefSubclassProc(hwnd, WM_SIZE, 0, size);
                }
                let _ = InvalidateRect(hwnd, std::ptr::null(), 0);
            }
        }
    } else if THROTTLE.load(Ordering::Relaxed) && resizing() {
        if msg == WM_TIMER && wparam == TIMER_ID {
            // A tick replays the newest size and then asks for the one paint this interval is
            // allowed. The replay goes through the previous procedure with the original message, so
            // winit sees the same size it would have seen immediately.
            let pending = PENDING.lock().ok().and_then(|mut slot| slot.take());
            if let Some(size) = pending {
                // SAFETY: the same window and the message its own procedure expects.
                unsafe {
                    DefSubclassProc(hwnd, WM_SIZE, 0, size);
                }
            }
            // SAFETY: the rectangle is null, which means the whole client area.
            unsafe {
                let _ = InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            return 0;
        }
        if msg == WM_SIZE {
            // Keep the newest size, act on it at the next tick.
            if let Ok(mut slot) = PENDING.lock() {
                *slot = Some(lparam);
            }
            return 0;
        }
        if msg == WM_PAINT {
            // Every size message asks for a paint of its own; dropping them until the next tick is
            // the whole point of the timer.
            return 0;
        }
    }
    let started = std::time::Instant::now();
    // SAFETY: everything else belongs to the previous procedure in the chain.
    let result = unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) };
    // A message that takes long enough to feel says where the freeze is: inside the window
    // procedure (winit → eframe → present), rather than Windows sitting on the message.
    let spent = started.elapsed();
    if spent >= std::time::Duration::from_millis(200) {
        trace_slow(msg, spent);
    }
    result
}

const WM_SIZE: Uint = 0x0005;
const WM_PAINT: Uint = 0x000F;
const WM_TIMER: Uint = 0x0113;
const WM_ENTERSIZEMOVE: Uint = 0x0231;
const WM_EXITSIZEMOVE: Uint = 0x0232;

use std::sync::atomic::{AtomicBool, Ordering};

/// Whether Windows is inside its own resize loop right now.
///
/// The modal loop runs inside `DefSubclassProc(WM_NCLBUTTONDOWN)`, so from out here the only way to
/// see it is the pair of messages it brackets: a gap between frames means something quite
/// different inside that loop (the window was being dragged) than outside it (the reader simply
/// was not typing).
static RESIZING: AtomicBool = AtomicBool::new(false);

/// Whether the window manager is currently moving or sizing the window.
pub(crate) fn resizing() -> bool {
    RESIZING.load(Ordering::Relaxed)
}

/// Whether paints are coalesced onto a timer while the window is being dragged.
///
/// Off by default and switched per run through `JUST_OPEN_THROTTLE_PAINT`: it changes how often the
/// window is allowed to present during a resize, which is the knob that decides whether a drag
/// feels smooth or pays for every message Windows sends.
static THROTTLE: AtomicBool = AtomicBool::new(false);

/// The size Windows last asked for while a drag was in flight, held instead of acted on.
///
/// A resize message makes eframe paint, and that paint presents: on this machine a present can take
/// seconds, and because the message is delivered synchronously the whole drag waits with it. Holding
/// the size and replaying only the latest one from the timer means the loop never presents more often
/// than once per tick.
static PENDING: std::sync::Mutex<Option<Lparam>> = std::sync::Mutex::new(None);

/// The timer that stands in for the resize messages while a drag is in progress.
const TIMER_ID: usize = 0x6a6f_6472;
/// One frame per timer tick; the same `USER_TIMER_MINIMUM` GPUI asks for.
const TIMER_MS: u32 = 10;

/// Write the resize messages to `%TEMP%\edges.log` when `JUST_OPEN_EDGES_LOG` is set.
///
/// The frame stall log says the UI thread stopped for seconds; this says whether Windows was
/// still sending resize messages during that time, which separates "we are blocked" from "the
/// window manager is waiting for us".
fn trace(msg: Uint, lparam: Lparam) {
    if std::env::var_os("JUST_OPEN_EDGES_LOG").is_none()
        || !matches!(msg, WM_SIZE | WM_PAINT | WM_ENTERSIZEMOVE | WM_EXITSIZEMOVE)
    {
        return;
    }
    use std::io::Write;
    use std::time::{SystemTime, UNIX_EPOCH};
    let millis =
        SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis());
    let width = (lparam as i32) & 0xFFFF;
    let height = ((lparam as i32) >> 16) & 0xFFFF;
    let path = std::env::temp_dir().join("edges.log");
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{millis} msg 0x{msg:04X} {width}x{height}");
    }
}

/// Write a message whose handling alone took longer than the eye can miss.
fn trace_slow(msg: Uint, spent: std::time::Duration) {
    if std::env::var_os("JUST_OPEN_EDGES_LOG").is_none() {
        return;
    }
    use std::io::Write;
    use std::time::{SystemTime, UNIX_EPOCH};
    let millis =
        SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis());
    let path = std::env::temp_dir().join("edges.log");
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{millis} slow 0x{msg:04X} {}ms", spent.as_millis());
    }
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
