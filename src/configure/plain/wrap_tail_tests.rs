//! Tests for the plain body's background wrap index worker.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use crate::app::view::wrap::Metrics;
use crate::app::view::wrap_map::WrapMap;

fn mapped_state(rows: usize) -> (crate::TabState, std::path::PathBuf) {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let serial = NEXT.fetch_add(1, Ordering::Relaxed);
    let name = format!("silens-wrap-tail-{}-{rows}-{serial}.txt", std::process::id());
    let path = std::env::temp_dir().join(name);
    let text: String =
        (0..rows).map(|row| format!("row {row} with enough words to wrap\n")).collect();
    std::fs::write(&path, text).expect("the fixture file");
    let mapped = crate::app::mapped::Mapped::open(&path).expect("a mapping");
    let doc = super::super::doc::Doc::from_mapped(Arc::new(mapped));
    let mut state = crate::TabState::default();
    state.edit.editor = Some(doc);
    (state, path)
}

#[test]
fn a_mapped_index_is_filled_by_its_worker_and_released() {
    let rows = 400;
    let (mut state, path) = mapped_state(rows);
    let lines = state.edit.editor.as_ref().expect("the model").line_count();
    state.view.wrap_cache = Some(WrapMap::new(60.0, Metrics::estimate(13.0), lines));

    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        super::advance(&mut state, true);
        if state.view.wrap_cache.as_ref().expect("the index").is_complete() {
            break;
        }
        assert!(Instant::now() < deadline, "the wrap worker never finished");
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(state.view.wrap_tail.is_none(), "a finished worker is let go of");
    let map = state.view.wrap_cache.as_ref().expect("the index");
    assert_eq!(map.measured(), lines, "the worker measured every row");
    assert!(map.total() >= lines, "wrapped rows occupy at least one line each");
    let _ = std::fs::remove_file(&path);
}

#[test]
fn a_finished_index_is_not_measured_again() {
    let rows = 8;
    let (mut state, path) = mapped_state(rows);
    let lines = state.edit.editor.as_ref().expect("the model").line_count();
    let mut map = WrapMap::new(60.0, Metrics::estimate(13.0), lines);
    let doc = state.edit.editor.as_ref().expect("the model");
    while map.extend(doc, lines) {}
    assert!(map.is_complete(), "the fixture index is already whole");
    state.view.wrap_cache = Some(map);

    super::advance(&mut state, true);
    assert!(state.view.wrap_tail.is_none(), "nothing is launched for a complete index");
    let _ = std::fs::remove_file(&path);
}

#[test]
fn wrap_off_leaves_the_index_and_its_worker_alone() {
    let rows = 8;
    let (mut state, path) = mapped_state(rows);
    let lines = state.edit.editor.as_ref().expect("the model").line_count();
    state.view.wrap_cache = Some(WrapMap::new(60.0, Metrics::estimate(13.0), lines));

    super::advance(&mut state, false);
    assert!(state.view.wrap_tail.is_none(), "no worker starts while wrap is off");
    assert!(!state.view.wrap_cache.as_ref().expect("the index").is_complete());
    let _ = std::fs::remove_file(&path);
}
