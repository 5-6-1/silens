use super::*;

#[test]
fn a_row_is_only_flipped_when_wrap_and_grammar_both_allow_it() {
    assert!(allowed(false, false));
    assert!(!allowed(true, false), "a wrapped row is cut by width, and the cut would be wrong");
    assert!(
        !allowed(false, true),
        "a coloured row is a job in logical order; reversing it recolours"
    );
}

#[test]
fn a_cut_row_is_never_reversed() {
    // The painter reads a window of the row; reversing a window is not reversing the row.
    assert_eq!(drawn("שלום", 4), None, "the row fills the bound, so it may be cut there");
    assert!(drawn("שלום", 64).is_some(), "a whole right-to-left row is reversed");
    assert_eq!(drawn("hello", 64), None, "a Latin row keeps its own order");
}

#[test]
fn the_mirror_of_a_visual_slot_is_its_complement() {
    // Five characters drawn backwards: the slot before the first glyph is the slot after the
    // last character, and the ends swap.
    assert_eq!(mirror(5, 0), 5);
    assert_eq!(mirror(5, 2), 3);
    assert_eq!(mirror(5, 5), 0);
    assert_eq!(mirror(5, 9), 0, "a pointer past the end is clamped to the start");
}
