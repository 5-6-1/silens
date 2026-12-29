//! The background wrap index worker for a plain text body.
//!
//! A read-only tab paints from a file mapping, so its wrap index is measured on its own thread:
//! a 500 MB file needs four million rows measured, and stepping 256 rows per frame took seconds
//! of frames. The plain configuration starts and advances that worker here, beside the body that
//! owns the wrap cache, instead of leaving it in `App::viewer_body`.

use crate::TabState;

/// Start or advance the wrap index worker for one tab, when `wrap_on` is enabled.
///
/// Does nothing while wrap is off, no index exists yet, or the index is already complete. A
/// mapping is the only body the worker reads; an in-memory rope is measured by the view itself.
pub(super) fn advance(state: &mut TabState, wrap_on: bool) {
    if !wrap_on {
        return;
    }
    let mapped = match state.edit.editor.as_ref() {
        Some(doc) => doc.mapped_arc(),
        None => return,
    };
    let Some(map) = state.view.wrap_cache.as_mut() else {
        return;
    };
    if map.is_complete() {
        return;
    }
    if state.view.wrap_tail.is_none()
        && let Some(mapped) = mapped
    {
        let (usable, metrics, rows, from) =
            (map.usable(), map.metrics(), map.rows(), map.measured());
        state.view.wrap_tail = Some(super::job::Batch::<super::wrap_map::Measured>::spawn(
            "wrap index",
            0,
            move |sender, _| {
                super::wrap_map::measure_mapping(mapped, usable, metrics, rows, from, &sender);
            },
        ));
    }
    let mut finished = false;
    if let Some(tail) = state.view.wrap_tail.as_mut() {
        let alive = tail.drain(|batch| map.push_measured(batch));
        finished = !alive;
    }
    if map.is_complete() || finished {
        state.view.wrap_tail = None;
    }
}

#[cfg(test)]
#[path = "wrap_tail_tests.rs"]
mod tests;
