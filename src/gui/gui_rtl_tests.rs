//! A right-to-left row: drawn backwards, and flush right.
//!
//! The painter lays every row out left to right, so a Hebrew row is reversed here. This pins the
//! two visible facts — the glyphs are in reverse order, and the row ends at the right edge instead
//! of starting at the gutter — because the pointer, the caret and the band all measure from that
//! edge and would otherwise agree with a drawing that is wrong.

use super::gui_caret_tests::{app_with, frame, shapes};

#[test]
fn a_hebrew_row_is_drawn_backwards_and_flush_right() {
    let ctx = egui::Context::default();
    // Two rows, one Hebrew and one Latin, so the two measurements can be compared in one frame.
    let mut app = app_with("שלום\nabc\n");
    let out = frame(&ctx, &mut app, Vec::new());
    let (_, drawn) = shapes(&out);
    let reversed = drawn
        .iter()
        .find(|item| item.galley.text().contains("םולש"))
        .expect("the Hebrew row is drawn back to front");
    let latin = drawn
        .iter()
        .find(|item| item.galley.text().starts_with("abc"))
        .expect("the Latin row is drawn as it is");
    // The Latin row starts at the gutter; the Hebrew row cannot, because it is pushed right.
    assert!(
        reversed.pos.x > latin.pos.x + 1.0,
        "the Hebrew row is pushed right of the gutter ({} vs {})",
        reversed.pos.x,
        latin.pos.x
    );
    // Flush right on a 900 point page: the row ends at the page's right edge, not at the gutter.
    let edge = reversed.pos.x + reversed.galley.size().x;
    assert!(
        (edge - 900.0).abs() < 40.0,
        "the Hebrew row ends at the page's right edge ({edge} vs 900)"
    );
    assert!(latin.pos.x < 100.0, "the Latin row starts at the gutter ({})", latin.pos.x);
}
