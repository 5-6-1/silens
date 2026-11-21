//! The probes a run can turn on, kept apart from the drawing they report on.
//!
//! Both are opt-in through the environment, so a normal run pays one `var_os` per frame.

use super::doc::Doc;

/// `JUST_OPEN_TIMING`: where horizontal scrolling actually is.
pub(crate) fn xscroll(x_offset: f32, max_x: f32) {
    if std::env::var_os("JUST_OPEN_TIMING").is_some() {
        eprintln!("[xscroll] x_offset={x_offset:.1} max_x={max_x:.1}");
    }
}

/// `JUST_OPEN_IME_LOG`: the caret and the size of the text behind it.
pub(crate) fn ime(ctx: &egui::Context, doc: &Doc) {
    if std::env::var_os("JUST_OPEN_IME_LOG").is_some() {
        let (line, column) = doc.line_col(super::helix_state::caret(ctx, doc));
        eprintln!("[input] buffer chars={} caret={line}:{column}", doc.text().chars().count());
    }
}
