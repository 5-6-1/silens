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

#[test]
fn the_text_cursor_is_an_i_beam_even_mid_drag() {
    // egui stops calling the widget hovered while a drag is in flight, so reading the hover alone
    // made the I-beam blink back to the arrow during a selection (m17923).
    assert!(shows_text_cursor(true, false, false), "over the text: I-beam");
    assert!(shows_text_cursor(false, true, false), "dragging a selection: still I-beam");
    assert!(shows_text_cursor(true, true, false), "both: I-beam");
    assert!(!shows_text_cursor(false, false, false), "away from the text: the arrow");
    assert!(!shows_text_cursor(true, true, true), "the gutter folds, so no I-beam there");
}
