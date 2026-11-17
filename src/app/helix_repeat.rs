//! `Alt-.` repeats the last motion, the way hx's `repeat_last_motion` re-runs the one it stored.
//!
//! hx stores a motion only where the command calls `Editor::apply_motion`, and it runs the stored
//! command once per count (the command's own count is baked in). In this editor only `f` / `t`
//! qualify: hx's `move_word_impl` sets the selection itself and never registers the motion, so
//! `w` / `b` / `e` cannot be repeated and neither can `h` / `j` / `k` / `l`.

use super::helix::{Motion, Step};

/// The motion a repeat would run, with the count it ran with and whether it extended.
#[derive(Clone, Copy)]
pub(crate) struct Last {
    pub(crate) motion: Motion,
    pub(crate) count: usize,
    pub(crate) extend: bool,
}

fn state_id() -> egui::Id {
    egui::Id::unique("just-open/helix-repeat")
}

/// Keeps the motion for `Alt-.`. hx keeps it after a repeat as well, so the last motion survives
/// being re-run.
pub(crate) fn remember(ctx: &egui::Context, motion: Motion, count: usize, extend: bool) {
    ctx.data_mut(|data| {
        data.insert_temp(state_id(), Last { motion, count, extend });
    });
}

/// Stores the motion a step just ran, when a repeat could run it again.
pub(crate) fn remember_step(ctx: &egui::Context, step: &Step) {
    let (motion, count, extend) = match step {
        Step::Move { motion, count } => (*motion, *count, false),
        Step::Extend { motion, count } => (*motion, *count, true),
        _ => return,
    };
    if matches!(motion, Motion::Find { .. }) {
        remember(ctx, motion, count, extend);
    }
}

/// The stored motion, if a repeat has one to run.
pub(crate) fn last(ctx: &egui::Context) -> Option<Last> {
    ctx.data(|data| data.get_temp::<Last>(state_id()))
}

/// Runs the stored motion `repeat` times, the way hx re-runs it once per count. The stored count
/// is the motion's own, so `2f` repeated once searches twice as far as one `2f`.
pub(crate) fn replay(
    ctx: &egui::Context, doc: &super::doc::Doc, range: super::helix::Range, repeat: usize,
) -> Option<super::helix::Range> {
    let kept = last(ctx)?;
    let mut moved = range;
    for _ in 0..repeat.max(1) {
        moved = super::helix_motion::apply(doc, moved, kept.motion, kept.count, kept.extend);
    }
    Some(moved)
}

#[cfg(test)]
#[path = "helix_repeat_tests.rs"]
mod tests;
