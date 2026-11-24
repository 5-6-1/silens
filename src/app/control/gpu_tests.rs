//! The GPU error handler writes a bounded log instead of panicking.

use super::{LIMIT, line, path};

#[test]
fn an_error_is_written_with_its_number() {
    let text = line(0, "Failed to wait for GPU to come idle").expect("the first error is written");
    assert_eq!(text, "[gpu] #0: Failed to wait for GPU to come idle");
    assert!(line(LIMIT - 1, "one before the limit").is_some());
}

#[test]
fn the_log_stops_at_the_limit() {
    assert!(line(LIMIT, "over the limit").is_none());
    assert!(line(LIMIT + 40, "far over the limit").is_none());
}

#[test]
fn the_log_sits_beside_the_panic_log() {
    assert!(
        path().ends_with("just-open-gpu.log"),
        "the GPU log belongs in the temp directory: {:?}",
        path()
    );
}
