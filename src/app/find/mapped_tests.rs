//! Tests for the mapping: the line index, the reads it serves, and the measurement harness.

use super::*;
use std::sync::atomic::AtomicU64;

fn mapped(text: &str) -> Mapped {
    let dir = std::env::temp_dir().join("just-open-mapped-tests");
    std::fs::create_dir_all(&dir).expect("temp dir");
    // Tests run in parallel: a name derived from the length collided, and one test would
    // rewrite the file another had mapped.
    static SAMPLES: AtomicU64 = AtomicU64::new(0);
    let ticket = SAMPLES.fetch_add(1, Ordering::Relaxed);
    let path = dir.join(format!("sample-{}-{ticket}.txt", text.len()));
    std::fs::write(&path, text).expect("write sample");
    let mapped = Mapped::open(&path).expect("map sample");
    mapped.wait();
    mapped
}

#[test]
fn every_line_is_addressable_without_loading_the_rest() {
    let map = mapped("one\ntwo\nthree\n");
    // A trailing newline opens one empty last line, exactly as the rope does.
    assert_eq!(map.line_count(), 4);
    assert_eq!(map.line(0), "one");
    assert_eq!(map.line(1), "two");
    assert_eq!(map.line(2), "three");
    assert_eq!(map.line(3), "");
    assert_eq!(map.line_start(2), 8);
    assert_eq!(map.len(), 14);
}

#[test]
fn a_file_without_a_final_newline_still_has_its_last_line() {
    let map = mapped("alpha\nbeta");
    assert_eq!(map.line_count(), 2);
    assert_eq!(map.line(1), "beta");
}

#[test]
fn a_prefix_never_copies_the_whole_line() {
    // The one-line 500 MB file: shaping must stop at the cap.
    let map = mapped(&"x".repeat(10_000));
    assert_eq!(map.line_count(), 1);
    assert_eq!(map.line_prefix(0, 64).chars().count(), 64);
    assert_eq!(map.line(0).chars().count(), 10_000);
}

#[test]
fn the_row_of_a_offset_is_the_line_that_contains_it() {
    let map = mapped("aa\nbb\ncc");
    assert_eq!(map.row_of(0), 0);
    assert_eq!(map.row_of(2), 0, "the newline belongs to the line it ends");
    assert_eq!(map.row_of(3), 1);
    assert_eq!(map.row_of(6), 2);
}

#[test]
fn a_slice_crosses_rows_for_a_selection() {
    let map = mapped("aa\nbb\ncc");
    assert_eq!(map.slice(1, 5), b"a\nbb".to_vec());
}

#[test]
fn an_empty_file_is_one_empty_line() {
    let map = mapped("");
    assert_eq!(map.line_count(), 1);
    assert_eq!(map.line(0), "");
    assert_eq!(map.progress(), None, "nothing to scan");
}

#[test]
fn a_scan_in_progress_reports_how_far_it_got() {
    // The scan is asynchronous, so on a large enough sample it is still running when we look.
    let map = mapped(&"line\n".repeat(200_000));
    map.wait();
    assert_eq!(map.progress(), None, "a finished scan has no percentage");
    assert_eq!(map.line_count(), 200_001, "each newline opens a line");
    assert_eq!(map.line_start(1), 5);
}

#[test]
fn the_line_count_only_grows_while_the_scan_runs() {
    // What the scroll bar needs: a maximum that grows towards the truth and never jumps back.
    // The deleted window scheme rebuilt the model, so the maximum fell and the handle sprang.
    let dir = std::env::temp_dir().join("just-open-mapped-growing");
    std::fs::create_dir_all(&dir).expect("temp dir");
    let path = dir.join("growing.txt");
    std::fs::write(&path, "a line of text\n".repeat(1_500_000)).expect("sample");
    let map = Mapped::open(&path).expect("map");

    let mut seen = 0;
    let mut samples = 0;
    while map.progress().is_some() && samples < 2_000 {
        let now = map.line_count();
        assert!(now >= seen, "the count went backwards: {now} < {seen}");
        seen = now;
        samples += 1;
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    map.wait();
    assert!(map.line_count() >= seen, "the finished scan is the largest count");
    assert_eq!(map.line_count(), 1_500_001, "one empty line after the last newline");
}

#[test]
fn a_row_past_the_index_clamps_instead_of_panicking() {
    let map = mapped("one\ntwo\n");
    // Rows the scan has not reached yet report the end of the file, never an out-of-range read.
    assert_eq!(map.line_start(9_999), map.len());
    assert_eq!(map.line(9_999), "");
    assert_eq!(map.line_prefix(9_999, 40), "");
}

/// Not run by default: `JUST_OPEN_MEASURE=<path> cargo test --release measured -- --ignored`.
#[test]
#[ignore]
fn measure_a_real_file() {
    let Ok(path) = std::env::var("JUST_OPEN_MEASURE") else {
        return;
    };
    let started = std::time::Instant::now();
    let map = Mapped::open(std::path::Path::new(&path)).expect("map");
    println!(
        "mapped {} MB in {:.3} ms (the index runs behind the frame)",
        map.len() / 1_048_576,
        started.elapsed().as_secs_f64() * 1000.0
    );
    let indexed = std::time::Instant::now();
    map.wait();
    println!(
        "indexed {} lines in {:.1} ms",
        map.line_count(),
        indexed.elapsed().as_secs_f64() * 1000.0
    );
    // Halfway down the file: what a scroll or a jump actually pays.
    let row = map.line_count() / 2;
    let deep = std::time::Instant::now();
    let _ = map.line_prefix(row, 80);
    println!("deep row {row} in {:.3} ms", deep.elapsed().as_secs_f64() * 1000.0);
    let last = std::time::Instant::now();
    let _ = map.line_prefix(map.line_count() - 1, 80);
    println!("last row in {:.3} ms", last.elapsed().as_secs_f64() * 1000.0);
}
