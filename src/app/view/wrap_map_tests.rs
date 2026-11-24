//! Wrap indexing is measured and then trusted, so each rule gets its own case.

use super::*;

const SIZE: f32 = 13.0;
/// 10 ASCII characters fit one visual line at this width and size.
const WIDTH: f32 = 78.0;

fn measured(rows: &[&str]) -> WrapMap {
    let mut map = WrapMap::new(WIDTH, wrap::Metrics::estimate(SIZE), rows.len());
    let mut starts = vec![0];
    let mut total = 0;
    for row in rows {
        total += wrap::visual_lines(row, WIDTH, wrap::Metrics::estimate(SIZE));
        starts.push(total);
    }
    map.starts = starts;
    map
}

#[test]
fn without_wrapped_rows_every_visual_line_is_a_row() {
    let map = measured(&["one", "two", "three"]);
    assert!(map.is_complete());
    assert_eq!(map.total(), 3);
    assert_eq!(map.resolve(0), (0, 0));
    assert_eq!(map.resolve(2), (2, 0));
}

#[test]
fn a_width_that_keeps_moving_keeps_the_index() {
    // A window edge under the pointer: every frame brings a new width, and an index measured
    // for the last one would be thrown away by the next pixel. Two frames at one width (about
    // 33 ms at sixty a second) are what "the drag stopped" looks like.
    let mut map = measured(&["one", "two"]);
    for step in 1..=6 {
        assert!(map.settling(WIDTH + step as f32), "a moving width rebuilds nothing");
    }
    // The drag stopped: the frame that first sees the resting width still holds the old index,
    // and the next one is free to rebuild it — one rebuild, not one per pixel.
    assert!(map.settling(WIDTH + 6.0), "the first frame at a resting width still holds");
    assert!(!map.settling(WIDTH + 6.0), "the second frame may rebuild");
    assert!(!map.settling(WIDTH + 6.0), "and it stays steady");
}

#[test]
fn a_width_that_never_moved_does_not_rebuild() {
    let mut map = measured(&["one", "two"]);
    assert!(!map.settling(WIDTH));
    assert!(!map.settling(WIDTH));
}

#[test]
fn a_half_walked_index_counts_the_rest_at_the_measured_density() {
    // Every row wraps four times at this width: two rows measured, four lines each.
    let mut map = WrapMap::new(WIDTH, wrap::Metrics::estimate(SIZE), 4_000);
    map.starts = vec![0, 4, 8];
    assert_eq!(map.measured(), 2);
    assert_eq!(map.total(), 8);
    // Assuming one line per unmeasured row said 4 000 for a file that is about 16 000 lines
    // tall, so the scroll range of a rebuilt index collapsed and the page was pulled up.
    assert_eq!(map.total_estimate(), 16_000);
    // And a row past the walk sits where it really is, not a quarter of the way there.
    assert_eq!(map.first_visual_estimate(1_999), 8 + 1_997 * 4);
}

#[test]
fn an_index_that_measured_nothing_makes_no_promise_about_density() {
    let map = WrapMap::new(WIDTH, wrap::Metrics::estimate(SIZE), 40);
    assert_eq!(map.total_estimate(), 40, "one line per row until something is measured");
    assert_eq!(map.first_visual_estimate(7), 7);
}

#[test]
fn a_wrapped_row_owns_several_visual_lines() {
    let long = "a".repeat(25);
    let map = measured(&["one", &long, "three"]);
    assert_eq!(map.total(), 5);
    assert_eq!(map.resolve(1), (1, 0));
    assert_eq!(map.resolve(3), (1, 2));
    assert_eq!(map.resolve(4), (2, 0));
}

#[test]
fn a_column_maps_to_the_visual_line_that_holds_it() {
    let long = "a".repeat(25);
    let map = measured(&[&long]);
    assert_eq!(map.visual_of(0, 0, &long), 0);
    assert_eq!(map.visual_of(0, 10, &long), 1);
    assert_eq!(map.visual_of(0, 24, &long), 2);
}

#[test]
fn the_map_reports_whether_it_still_matches() {
    let map = measured(&["one"]);
    assert!(map.matches(WIDTH, wrap::Metrics::estimate(SIZE)));
    assert!(!map.matches(100.0, wrap::Metrics::estimate(SIZE)), "a new width");
    assert!(!map.matches(WIDTH, wrap::Metrics::estimate(14.0)), "a new font size");
}

#[test]
fn a_worker_measured_index_matches_the_one_the_frame_measures() {
    // The promise of moving the measurement off the frame: same numbers, different clock.
    let dir = std::env::temp_dir().join("just-open-wrap-worker");
    std::fs::create_dir_all(&dir).expect("temp dir");
    let path = dir.join("rows.txt");
    let line = "this row is long enough to wrap at a narrow width, twice over maybe\n";
    std::fs::write(&path, line.repeat(3_000)).expect("sample");

    let mapped = crate::app::mapped::Mapped::open(&path).expect("map");
    while mapped.progress().is_some() {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let doc = Doc::from_mapped(std::sync::Arc::new(mapped));
    // The document owns the mapping; the worker reads the same pages through this handle.
    let handle = doc.mapped_arc().expect("a mapped body");

    // The frame's own path, used as the reference.
    let mut expected = WrapMap::new(WIDTH, wrap::Metrics::estimate(SIZE), doc.line_count());
    while expected.extend(&doc, 256) {}

    // The worker's path.
    let mut actual = WrapMap::new(WIDTH, wrap::Metrics::estimate(SIZE), doc.line_count());
    let mut batched = crate::app::job::Batch::spawn("wrap test", 0, move |sender, _| {
        measure_mapping(handle, WIDTH, wrap::Metrics::estimate(SIZE), doc.line_count(), 0, &sender)
    });
    while batched.drain(|batch| actual.push_measured(batch)) {}

    assert_eq!(actual.measured(), expected.measured());
    assert_eq!(actual.total(), expected.total(), "same visual line count");
}

#[test]
fn an_index_catches_up_in_batches() {
    let doc = Doc::new("one\ntwo\nthree\nfour\n".to_owned());
    let mut map = WrapMap::new(WIDTH, wrap::Metrics::estimate(SIZE), 4);
    assert!(!map.is_complete());
    assert!(map.extend(&doc, 2));
    assert_eq!(map.measured(), 2, "only the budget was measured");
    assert!(!map.is_complete());
    assert!(map.extend(&doc, 2));
    assert!(map.is_complete());
    assert_eq!(map.total(), 4);
    assert!(!map.extend(&doc, 2), "nothing left to measure");
}

#[test]
fn an_edit_to_one_row_shifts_the_rows_after_it() {
    let doc = Doc::new("one\ntwo\nthree\n".to_owned());
    let mut map = WrapMap::new(WIDTH, wrap::Metrics::estimate(SIZE), 3);
    map.extend(&doc, 3);
    assert_eq!(map.first_visual(1), 1);

    let longer = Doc::new(format!("{}\ntwo\nthree\n", "a".repeat(25)));
    map.note_row_changed(&longer, 0);
    assert_eq!(map.resolve(0), (0, 0), "the row still starts where it did");
    assert_eq!(map.first_visual(1), 3, "the next row moved down two lines");
    assert_eq!(map.total(), 5);
}

#[test]
fn an_edit_that_keeps_the_line_count_leaves_the_totals_alone() {
    let doc = Doc::new("one\ntwo\n".to_owned());
    let mut map = WrapMap::new(WIDTH, wrap::Metrics::estimate(SIZE), 2);
    map.extend(&doc, 2);
    let before = map.total();
    let edited = Doc::new("1\n2\n".to_owned());
    map.note_row_changed(&edited, 0);
    assert_eq!(map.total(), before);
}

#[test]
fn a_row_past_the_cap_stops_the_index_instead_of_being_cut_short() {
    // 20 000 characters is the most the index reads. A row of 20 001 is not wrapped to 20 000
    // and left there: that page would end mid-row and never say so.
    let long = format!("{}\nsecond\n", "a".repeat(LINE_CAP + 1));
    let doc = Doc::new(long);
    let mut map = WrapMap::new(WIDTH, wrap::Metrics::estimate(SIZE), 2);
    assert!(map.long_row().is_none(), "nothing measured yet");
    assert!(!map.extend(&doc, 2), "measuring stopped at that row");
    assert_eq!(map.long_row(), Some(0), "and remembers which row it was");
    assert!(map.is_complete(), "the index will never cover this document");
    assert_eq!(map.measured(), 0, "the row itself was not counted");
    assert!(!map.extend(&doc, 2), "and re-measuring does not start over");
}

#[test]
fn a_row_exactly_at_the_cap_is_still_wrapped() {
    let doc = Doc::new(format!("{}\nsecond\n", "a".repeat(LINE_CAP)));
    let mut map = WrapMap::new(WIDTH, wrap::Metrics::estimate(SIZE), 2);
    assert!(map.extend(&doc, 2), "the cap itself is inside the index");
    assert!(map.long_row().is_none());
    assert!(map.is_complete());
    assert_eq!(map.measured(), 2);
}

#[test]
fn the_worker_reports_the_row_it_could_not_cover() {
    let dir = std::env::temp_dir().join("just-open-wrap-long");
    std::fs::create_dir_all(&dir).expect("a place for the sample");
    let path = dir.join("long.txt");
    std::fs::write(&path, format!("{}\nshort\n", "a".repeat(LINE_CAP + 50))).expect("sample");
    let mapped = crate::app::mapped::Mapped::open(&path).expect("map");
    while mapped.progress().is_some() {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let handle = std::sync::Arc::new(mapped);
    let mut map = WrapMap::new(WIDTH, wrap::Metrics::estimate(SIZE), 2);
    let mut batched = crate::app::job::Batch::spawn("wrap long", 0, move |sender, _| {
        measure_mapping(handle, WIDTH, wrap::Metrics::estimate(SIZE), 2, 0, &sender)
    });
    while batched.drain(|batch| map.push_measured(batch)) {}
    assert_eq!(
        map.long_row(),
        Some(0),
        "the worker says which row it stopped at instead of sending a truncated count"
    );
}
