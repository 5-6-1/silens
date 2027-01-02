//! How large a file may be before the automatic whole-file read stands down.
//!
//! A file at or above `READ_ONLY_BYTES` opens mapped and read-only: the first screen paints from
//! the file-backed pages and the tab costs nothing beyond them. The automatic read turns that
//! into an in-memory rope after the first idle moment — right for a file the reader is about to
//! edit, wasteful for a very large one that is only being read: a 100 MB text grew the process by
//! 283 MB in the comparison run. The reader's explicit switch to an editing configuration stays
//! unbounded; only the unasked-for read is budgeted.

/// The largest file the automatic read loads whole, in bytes.
pub(crate) const AUTO_LOAD_BYTES: u64 = 64 * 1024 * 1024;

/// Whether a file of `size` bytes is in the window where the automatic read applies.
pub(crate) fn automatic(size: u64) -> bool {
    (crate::READ_ONLY_BYTES..=AUTO_LOAD_BYTES).contains(&size)
}

#[cfg(test)]
#[path = "load_guard_tests.rs"]
mod load_guard_tests;
