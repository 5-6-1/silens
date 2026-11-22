//! The palette's own invariants: the tokens resolve, a blend moves every channel, and a hit is a
//! selection in the same family.

use super::chrome::VEIL_ALPHA;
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

fn luma(colour: egui::Color32) -> f32 {
    0.299 * colour.r() as f32 + 0.587 * colour.g() as f32 + 0.114 * colour.b() as f32
}

#[test]
fn each_surface_step_stands_apart_from_the_one_below_it() {
    // Five levels, five colours: the busy overlay must not read as the paper, and a card must not
    // read as a panel. The lowest level is the paper itself, by definition.
    for dark in [false, true] {
        set_dark(dark);
        begin_frame();
        let steps = [Surface::Lowest, Surface::Low, Surface::Base, Surface::High, Surface::Highest];
        assert_eq!(surface(Surface::Lowest), card());
        for pair in steps.windows(2) {
            let (below, above) = (surface(pair[0]), surface(pair[1]));
            assert_ne!(below, above, "{pair:?} shares one colour");
        }
    }
}

#[test]
fn a_higher_surface_moves_away_from_the_paper_in_the_m3_direction() {
    // M3's elevation tint is the primary over the surface, so on a dark paper a higher panel is
    // lighter and on a light paper it is darker. The test states the direction rather than a hex,
    // because the direction is the rule every pack has to satisfy.
    for dark in [false, true] {
        set_dark(dark);
        begin_frame();
        let low = luma(surface(Surface::Low));
        let high = luma(surface(Surface::Highest));
        if dark {
            assert!(high > low, "a dark paper must lift: {low} -> {high}");
        } else {
            assert!(high < low, "a light paper must settle: {low} -> {high}");
        }
    }
}

#[test]
fn the_bands_are_opaque_until_mica_is_accepted() {
    // The veil is what makes Mica visible, so it has to be a property of the band colour and not
    // of each caller: an accepted backdrop turns every band into glass, a refused one leaves the
    // look exactly as it was.
    forget_mica();
    pretend_mica(false);
    let opaque = band();
    assert_eq!(opaque, chrome(), "no Mica must mean the opaque chrome");
    assert_eq!(opaque.a(), 255);

    pretend_mica(true);
    let veil = band();
    // `Color32` stores premultiplied bytes, so the veil is compared with the same constructor
    // rather than with the raw channels of the opaque colour.
    let glass =
        Color32::from_rgba_unmultiplied(chrome().r(), chrome().g(), chrome().b(), VEIL_ALPHA);
    assert_eq!(veil, glass);
    assert_eq!(veil.a(), VEIL_ALPHA, "an accepted backdrop must let it through");

    forget_mica();
    assert_eq!(band(), chrome(), "forgetting must restore the opaque look");
}
