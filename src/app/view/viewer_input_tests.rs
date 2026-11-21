//! When a press starts a selection and when a drag extends one.

use super::*;

#[test]
fn a_press_anchors_the_selection_and_the_next_frame_extends_it() {
    // The bug the reader reported as "the first character cannot be selected": nothing anchored
    // at the press, so the selection began where the six-pixel drag threshold passed.
    assert_eq!(pointer_move(false, true, true), Some(PointerMove::Anchor), "the press anchors");
    assert_eq!(pointer_move(false, false, true), Some(PointerMove::Extend), "later frames grow");
}

#[test]
fn shift_extends_from_the_press_and_a_release_does_nothing() {
    assert_eq!(pointer_move(true, true, true), Some(PointerMove::Extend), "shift-press extends");
    assert_eq!(pointer_move(false, false, false), None, "a release without a button is no move");
    assert_eq!(
        pointer_move(false, true, false),
        Some(PointerMove::Anchor),
        "a press always anchors"
    );
}
