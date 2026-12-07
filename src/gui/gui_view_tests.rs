//! The window read back as data: `--cmd view` must describe the same pixels the frame painted.
//!
//! Kept out of `gui_chord_tests` for the line budget; the test needs its own tiny fixture.

use egui::Event;

use super::harness::{app_with, frame};

#[test]
fn the_view_snapshot_reports_the_place_the_caret_is_drawn() {
    // The reader's report: the block was drawn a row off while the model was right. The snapshot
    // is built from the painter's own mapping, so it fails whenever the two disagree.
    let ctx = egui::Context::default();
    let mut app = app_with("one\ntwo\nthree\n");
    frame(&ctx, &mut app, Vec::new());
    for keys in ["x", "k", "x", ";"] {
        for ch in keys.chars() {
            frame(&ctx, &mut app, vec![Event::Text(ch.to_string())]);
        }
        let report = crate::app::view_snapshot::json(&ctx);
        assert!(report.contains("\"rows\""), "the snapshot is drawn: {report}");
        let doc = app.state[0].edit.editor.as_ref().expect("an editor");
        // hx's cursor cell, not the range's exclusive end: a forward range stops before its head,
        // which is why `x` on a line draws the block on the line it covers.
        let cursor = match doc.selection() {
            Some((anchor, head)) if head > anchor => doc.prev_char(head),
            _ => doc.caret(),
        };
        let (line, column) = doc.line_col(cursor);
        let need = format!("\"line\":{},\"column\":{}", line + 1, column + 1);
        assert!(
            report.contains(&need),
            "after `{keys}` the cursor cell must be on {}:{} — {report}",
            line + 1,
            column + 1
        );
    }
}
