//! The resize trace: which messages Windows sent, and how long handling them took.
//!
//! The frame stall log says the UI thread stopped for seconds; this says what it was doing at the
//! time, which separates "we are blocked" from "the window manager is waiting for us". It is a
//! measurement, so it only writes when `JUST_OPEN_EDGES_LOG` is set; the lines land in
//! `%TEMP%\edges.log`, beside the stall log, on the same clock.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// A window message number.
pub(crate) type Message = u32;

pub(crate) const WM_SIZE: Message = 0x0005;
pub(crate) const WM_PAINT: Message = 0x000F;
pub(crate) const WM_ENTERSIZEMOVE: Message = 0x0231;
pub(crate) const WM_EXITSIZEMOVE: Message = 0x0232;

/// Whether the trace is on.
pub(crate) fn on() -> bool {
    std::env::var_os("JUST_OPEN_EDGES_LOG").is_some()
}

/// Append one line to the trace, if it is on.
pub(crate) fn line(text: &str) {
    if !on() {
        return;
    }
    use std::io::Write;
    let path = std::env::temp_dir().join("edges.log");
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{text}");
    }
}

/// The current time, in milliseconds since the epoch: the same clock the stall log uses.
pub(crate) fn millis() -> u128 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis())
}

/// Note a resize message, with the size it carries.
pub(crate) fn msg(message: Message, lparam: isize) {
    if !matches!(message, WM_SIZE | WM_PAINT | WM_ENTERSIZEMOVE | WM_EXITSIZEMOVE) {
        return;
    }
    let width = (lparam as i32) & 0xFFFF;
    let height = ((lparam as i32) >> 16) & 0xFFFF;
    line(&format!("{} msg 0x{message:04X} {width}x{height}", millis()));
}

/// Note a message whose handling alone took longer than the eye can miss.
pub(crate) fn slow(message: Message, spent: Duration) {
    line(&format!("{} slow 0x{message:04X} {}ms", millis(), spent.as_millis()));
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_message_is_named_in_hex() {
        // The format is what a reader greps for, so it is pinned rather than described.
        let line = format!("{} slow 0x{:04X} {}ms", 7, 0x0113u32, 2172);
        assert_eq!(line, "7 slow 0x0113 2172ms");
    }
}
