//! The probes a run can turn on, kept apart from the drawing they report on.
//!
//! These three probes are opt-in through the environment. A normal frame also checks other
//! variables: `SILENS_IME_LOG` in `viewer.rs` and `viewer_ime.rs`, `SILENS_OFFSET_LOG` in
//! `wrap_hold.rs`, and `SILENS_TIMING` in `viewport_watch.rs`, so it pays at least six `var_os`
//! calls.

use super::doc::Doc;

/// `SILENS_TIMING`: where horizontal scrolling actually is.
pub(crate) fn xscroll(x_offset: f32, max_x: f32) {
    if std::env::var_os("SILENS_TIMING").is_some() {
        eprintln!("[xscroll] x_offset={x_offset:.1} max_x={max_x:.1}");
    }
}

/// `SILENS_IME_LOG`: the caret and the size of the text behind it.
pub(crate) fn ime(ctx: &egui::Context, doc: &Doc) {
    if std::env::var_os("SILENS_IME_LOG").is_some() {
        let (line, column) = doc.line_col(super::helix_state::caret(ctx, doc));
        eprintln!("[input] buffer chars={} caret={line}:{column}", doc.text().chars().count());
    }
}

/// `SILENS_OFFSET_LOG`: why the view sits where it sits this frame.
pub(crate) fn offset(
    offset: f32, held: Option<f32>, max_offset: f32, lines: usize, viewport_h: f32, scroll: f32,
    follow: bool,
) {
    if std::env::var_os("SILENS_OFFSET_LOG").is_some() {
        eprintln!(
            "[offset] {offset:.1} held={held:?} max={max_offset:.1} lines={lines} \
             vh={viewport_h:.1} scroll={scroll:.1} follow={follow}"
        );
    }
}
