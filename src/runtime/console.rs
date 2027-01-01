//! Releases a console window the system created for this process alone.
//!
//! A console-subsystem program started from the shell or a shortcut gets a console window of its
//! own, which sits behind the editor as a black rectangle nobody asked for. A program started
//! from a terminal, or with redirected streams, shares that terminal or pipe and must keep it:
//! `--cmd`, `--mcp` and the probes print there. Only the case where this process is the sole
//! reader of its console is released, and the console streams are pointed at the null device
//! first so a later `print!` or panic still has a valid handle.

/// True when this process is the only one attached to its console: the system created it for us.
fn sole_owner(processes: u32) -> bool {
    processes == 1
}

#[cfg(windows)]
mod platform {
    use std::ffi::c_void;

    const STD_INPUT_HANDLE: u32 = -10i32 as u32;
    const STD_OUTPUT_HANDLE: u32 = -11i32 as u32;
    const STD_ERROR_HANDLE: u32 = -12i32 as u32;
    const GENERIC_READ: u32 = 0x8000_0000;
    const GENERIC_WRITE: u32 = 0x4000_0000;
    const FILE_SHARE_READ: u32 = 1;
    const FILE_SHARE_WRITE: u32 = 2;
    const OPEN_EXISTING: u32 = 3;
    const FILE_ATTRIBUTE_NORMAL: u32 = 0x80;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetConsoleProcessList(list: *mut u32, count: u32) -> u32;
        fn FreeConsole() -> i32;
        fn GetStdHandle(which: u32) -> *mut c_void;
        fn SetStdHandle(which: u32, handle: *mut c_void) -> i32;
        fn GetConsoleMode(handle: *mut c_void, mode: *mut u32) -> i32;
        fn CreateFileW(
            name: *const u16, access: u32, share: u32, security: *mut c_void, creation: u32,
            flags: u32, template: *mut c_void,
        ) -> *mut c_void;
    }

    /// Whether the console is this process's alone.
    pub(super) fn owns_console_alone() -> bool {
        let mut ids = [0u32; 2];
        // SAFETY: writes at most `ids.len()` process ids into a live buffer.
        let count = unsafe { GetConsoleProcessList(ids.as_mut_ptr(), ids.len() as u32) };
        super::sole_owner(count)
    }

    /// Whether a standard stream still points at the console rather than a pipe or a file.
    fn is_console_stream(which: u32) -> bool {
        // SAFETY: plain handle queries; `mode` is a live local.
        unsafe {
            let handle = GetStdHandle(which);
            let mut mode = 0u32;
            !handle.is_null() && GetConsoleMode(handle, &mut mode) != 0
        }
    }

    /// Point one console stream at `NUL`, keeping its access direction.
    fn silence(which: u32, access: u32) {
        if !is_console_stream(which) {
            // A redirected stream already survives the console going away; leave it alone.
            return;
        }
        let name: [u16; 4] = [b'N' as u16, b'U' as u16, b'L' as u16, 0];
        // SAFETY: valid NUL-terminated name, no pointers retained past the call.
        unsafe {
            let null = CreateFileW(
                name.as_ptr(),
                access,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                std::ptr::null_mut(),
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                std::ptr::null_mut(),
            );
            if !null.is_null() && null != (-1isize as *mut c_void) {
                SetStdHandle(which, null);
            }
        }
    }

    /// Detach from the console window after every console stream has a safe replacement.
    pub(super) fn detach() {
        silence(STD_INPUT_HANDLE, GENERIC_READ);
        silence(STD_OUTPUT_HANDLE, GENERIC_WRITE);
        silence(STD_ERROR_HANDLE, GENERIC_WRITE);
        // SAFETY: detaches this process from its console; no memory is touched.
        unsafe {
            FreeConsole();
        }
    }
}

/// Release the console window when the system created it just for this process.
pub(crate) fn release_sole_console() {
    #[cfg(windows)]
    if platform::owns_console_alone() {
        platform::detach();
    }
}

#[cfg(test)]
#[path = "console_tests.rs"]
mod tests;
