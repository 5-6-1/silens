//! When a press starts a selection and when a drag extends one.

use super::*;

#[test]
fn a_new_press_starts_a_selection_instead_of_extending_one() {
    // The bug: a fresh tab has its caret at 0, so extending selected from the document top.
    assert!(!extends_selection(false, true, true), "drag start must anchor at the press");
    assert!(!extends_selection(false, false, false), "a click places the caret");
}

#[test]
fn a_continuing_drag_and_shift_both_extend() {
    assert!(extends_selection(false, true, false), "the second dragged frame extends");
    assert!(extends_selection(true, false, false), "shift-click extends");
    assert!(extends_selection(true, true, true), "shift-drag extends too");
}
