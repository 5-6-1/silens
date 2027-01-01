//! Standard streams for the entry points that print.
//!
//! The built program uses the GUI subsystem, so the system never creates a console window for it.
//! CLI entry points (`--cmd`, `--mcp`, bench, probes) still print through stdio: when a stream is
//! missing because the program was started from a terminal, it attaches to that terminal; when
//! there is no terminal to attach to, the missing streams point at the null device so a later
//! `print!` or panic still writes somewhere valid. Redirected pipes and files are left alone.

#[cfg(windows)]
mod platform {
    use std::ffi::c_void;

    const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
    const STD_INPUT_HANDLE: u32 = -10i32 as u32;
    const STD_OUTPUT_HANDLE: u32 = -11i32 as u32;
    const STD_ERROR_HANDLE: u32 = -12i32 as u32;
    const GENERIC_READ: u32 = 0x8000_0000;
    const GENERIC_WRITE: u32 = 0x4000_0000;
    const FILE_SHARE_READ: u32 = 1;
    const FILE_SHARE_WRITE: u32 = 2;
    const OPEN_EXISTING: u32 = 3;
    const FILE_ATTRIBUTE_NORMAL: u32 = 0x80;
    const INVALID_HANDLE: *mut c_void = -1isize as *mut c_void;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn AttachConsole(process: u32) -> i32;
        fn GetStdHandle(which: u32) -> *mut c_void;
        fn SetStdHandle(which: u32, handle: *mut c_void) -> i32;
        fn CreateFileW(
            name: *const u16, access: u32, share: u32, security: *mut c_void, creation: u32,
            flags: u32, template: *mut c_void,
        ) -> *mut c_void;
    }

    /// Whether a standard stream already has a handle (a pipe, a file, or an inherited console).
    fn has_handle(which: u32) -> bool {
        // SAFETY: plain handle query.
        let handle = unsafe { GetStdHandle(which) };
        !handle.is_null() && handle != INVALID_HANDLE
    }

    /// Install `device` as one standard stream.
    fn install(which: u32, device: &str, access: u32) {
        let wide: Vec<u16> = device.encode_utf16().chain(std::iter::once(0)).collect();
        // SAFETY: `wide` is a live NUL-terminated name, no pointer outlives the call.
        unsafe {
            let handle = CreateFileW(
                wide.as_ptr(),
                access,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                std::ptr::null_mut(),
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                std::ptr::null_mut(),
            );
            if !handle.is_null() && handle != INVALID_HANDLE {
                SetStdHandle(which, handle);
            }
        }
    }

    /// Give the printing entry points valid streams without creating any console window.
    pub(super) fn ensure_stdio() {
        let streams = [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE];
        if streams.iter().all(|which| has_handle(*which)) {
            // The caller redirected or inherited these streams; keep them.
            return;
        }
        // SAFETY: attaches to the parent's console when it has one; nothing is created.
        let attached = unsafe { AttachConsole(ATTACH_PARENT_PROCESS) } != 0;
        let access = GENERIC_READ | GENERIC_WRITE;
        let devices =
            if attached { ["CONIN$", "CONOUT$", "CONOUT$"] } else { ["NUL", "NUL", "NUL"] };
        for (which, device) in streams.iter().zip(devices) {
            if !has_handle(*which) {
                install(*which, device, access);
            }
        }
    }
}

/// Give CLI entry points stdout, stderr and stdin without opening a console window.
pub(crate) fn attach_stdio() {
    #[cfg(windows)]
    platform::ensure_stdio();
}

#[cfg(test)]
#[path = "console_tests.rs"]
mod tests;
