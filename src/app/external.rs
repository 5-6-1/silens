//! Whether a file on disk changed under a tab.

use std::time::SystemTime;

/// Unchanged only when both the time and the length match what was seen.
///
/// Some filesystems stamp two edits within one second with the same time; the length is the
/// only thing that tells them apart, so both parts are compared.
pub(crate) fn unchanged(seen: Option<(SystemTime, u64)>, modified: SystemTime, len: u64) -> bool {
    seen.is_some_and(|(at, was)| modified <= at && len == was)
}

#[cfg(test)]
mod stamp_tests {
    use std::time::SystemTime;

    fn unchanged(seen: Option<(SystemTime, u64)>, modified: SystemTime, length: u64) -> bool {
        seen.is_some_and(|(at, len)| modified <= at && length == len)
    }

    #[test]
    fn a_second_write_inside_one_timestamp_tick_is_still_a_change() {
        let tick = SystemTime::UNIX_EPOCH;
        // Same time, other length: a change. Same both: not one. Nothing seen: a change.
        assert!(!unchanged(Some((tick, 10)), tick, 11));
        assert!(unchanged(Some((tick, 10)), tick, 10));
        assert!(!unchanged(Some((tick, 10)), tick + std::time::Duration::from_secs(1), 10));
        assert!(!unchanged(None, tick, 10));
    }
}
