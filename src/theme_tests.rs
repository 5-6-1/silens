//! The palette's own invariants: the tokens resolve, a blend moves every channel, and a hit is a
//! selection in the same family.

use super::*;

#[test]
fn every_token_resolves_in_both_palettes() {
    for dark in [false, true] {
        set_dark(dark);
        begin_frame();
        let palette = active();
        assert_eq!(text(), palette.text);
        assert_eq!(card(), palette.card);
        assert_eq!(palette.error.to_array()[3], 255);
    }
}

#[test]
fn a_blend_moves_each_channel_towards_the_other_colour() {
    let mixed = blend(Color32::from_rgb(0, 0, 0), Color32::from_rgb(100, 200, 40), 0.5);
    assert_eq!((mixed.r(), mixed.g(), mixed.b()), (50, 100, 20));
    assert_eq!(blend(Color32::WHITE, Color32::BLACK, 0.0), Color32::WHITE);
    assert_eq!(blend(Color32::WHITE, Color32::BLACK, 1.0), Color32::BLACK);
}

#[test]
fn a_hit_and_a_selection_are_the_same_family() {
    // The two must not be unrelated colours: a hit is the selection blended towards the card,
    // and the current hit is the selection itself.
    let palette = active();
    assert_eq!(palette.find_current(), palette.selection);
    assert_ne!(palette.find_hit(), palette.selection);
}
