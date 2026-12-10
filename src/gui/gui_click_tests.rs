//! The right click: it may place the caret and it must leave the selection alone.
//!
//! A held right button used to count as a drag, because the input gate asked whether *a* pointer
//! button was down. The extend branch then ran on the secondary one and stretched the selection to
//! wherever the pointer was, which is what the reader saw as "right click keeps selecting".
//!
//! What makes these cases reproduce it: a press and its release in one frame's event list never
//! looks like a drag — egui has cleared the button by the time the application reads it. The bug
//! lives in the frame that holds the button down, so the press has a frame of its own.

use super::gui_tests::{FUNCTIONS, PAD, app_with, click_mode, press_mode};
use super::harness::row_h;
use egui::{PointerButton, Pos2};

#[test]
fn a_right_click_without_a_selection_selects_nothing() {
    let mut app = app_with(FUNCTIONS);
    press_mode(
        &mut app,
        Pos2::new(60.0, PAD + row_h() * 2.0 + row_h() / 2.0),
        PointerButton::Secondary,
    );
    let doc = app.state[0].edit.editor.as_ref().expect("model");
    assert!(doc.selection().is_none(), "the right click must not select anything on its own");
}

#[test]
fn a_right_click_inside_a_selection_keeps_it() {
    let mut app = app_with(FUNCTIONS);
    let doc = app.state[0].edit.editor.as_mut().expect("model");
    let from = doc.index_of(2, 0);
    let to = doc.index_of(2, 8);
    doc.move_caret(from, false);
    doc.move_caret(to, true);
    press_mode(
        &mut app,
        Pos2::new(60.0, PAD + row_h() * 2.0 + row_h() / 2.0),
        PointerButton::Secondary,
    );
    let doc = app.state[0].edit.editor.as_ref().expect("model");
    assert_eq!(doc.selection(), Some((from, to)), "the menu's cut and copy are about that text");
}

#[test]
fn a_right_click_away_from_a_selection_does_not_extend_it() {
    let mut app = app_with(FUNCTIONS);
    let doc = app.state[0].edit.editor.as_mut().expect("model");
    let from = doc.index_of(2, 0);
    let to = doc.index_of(2, 8);
    doc.move_caret(from, false);
    doc.move_caret(to, true);
    // The frame that holds the button down is the one that used to stretch the old selection: it
    // must leave it exactly as it was.
    press_mode(
        &mut app,
        Pos2::new(60.0, PAD + row_h() * 5.0 + row_h() / 2.0),
        PointerButton::Secondary,
    );
    let doc = app.state[0].edit.editor.as_ref().expect("model");
    assert_eq!(
        doc.selection(),
        Some((from, to)),
        "a held right button never stretches a selection"
    );
    // The click itself lands on the release frame, where a selection outside the pointer is
    // dropped and the caret moves to the menu's target.
    click_mode(
        &mut app,
        Pos2::new(60.0, PAD + row_h() * 5.0 + row_h() / 2.0),
        PointerButton::Secondary,
    );
    let doc = app.state[0].edit.editor.as_ref().expect("model");
    assert!(doc.selection().is_none(), "the click drops the old selection");
    assert_eq!(doc.line_col(doc.caret()).0, 5, "the caret lands on the clicked row");
}
