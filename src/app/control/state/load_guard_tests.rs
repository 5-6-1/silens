//! The automatic whole-file read has both a floor and a ceiling.

use super::{AUTO_LOAD_BYTES, automatic};

#[test]
fn the_automatic_read_stops_at_the_budget() {
    assert!(automatic(crate::READ_ONLY_BYTES), "the floor is inside the window");
    assert!(automatic(AUTO_LOAD_BYTES), "the ceiling itself is still read");
    assert!(!automatic(AUTO_LOAD_BYTES + 1), "one byte over stays mapped and read-only");
    assert!(!automatic(u64::MAX), "an enormous file stays mapped and read-only");
}

#[test]
fn a_small_file_never_needs_the_automatic_read() {
    assert!(!automatic(0));
    assert!(!automatic(crate::READ_ONLY_BYTES - 1), "below the guard it loads as it opens");
    const { assert!(AUTO_LOAD_BYTES > crate::READ_ONLY_BYTES, "the window is not empty") };
}
