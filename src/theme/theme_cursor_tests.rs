//! The block cursor's own invariants: it belongs to the selection, it stands apart from the
//! paper, and it is never the selection itself.

use egui::Color32;

use super::Palette;
use super::packs::{self, Choice};
use crate::theme_brightness::{MAX as BRIGHTNESS_MAX, MIN as BRIGHTNESS_MIN};

fn luma(colour: Color32) -> f32 {
    0.299 * colour.r() as f32 + 0.587 * colour.g() as f32 + 0.114 * colour.b() as f32
}

/// Every palette the reader can land on: the built-in one for each mode, then every pack, at both
/// ends of the brightness slider.
fn every_palette() -> Vec<(String, Palette)> {
    let mut out = Vec::new();
    for dark in [false, true] {
        let mode = if dark { "dark" } else { "light" };
        out.push((format!("{mode} · built-in"), packs::resolve(&choice(mode, None, 0))));
        for name in packs::pack_names() {
            for brightness in [BRIGHTNESS_MIN, 0, BRIGHTNESS_MAX] {
                out.push((
                    format!("{mode} · {name} · {brightness}"),
                    packs::resolve(&choice(mode, Some(name.clone()), brightness)),
                ));
            }
        }
    }
    out
}

fn choice(mode: &str, pack: Option<String>, brightness: i32) -> Choice {
    Choice { theme: mode.to_owned(), pack, brightness }
}

fn distance(a: Color32, b: Color32) -> f32 {
    let channel = |x: u8, y: u8| (f32::from(x) - f32::from(y)).powi(2);
    (channel(a.r(), b.r()) + channel(a.g(), b.g()) + channel(a.b(), b.b())).sqrt()
}

#[test]
fn the_block_cursor_stands_apart_from_the_paper() {
    // The whole point of the block: a reader must find it at a glance. 90 is where a shade stops
    // reading as "a slightly different paper" and starts reading as ink.
    for (name, palette) in every_palette() {
        let ink = palette.cursor();
        let paper = luma(palette.card);
        let apart = (luma(ink) - paper).abs();
        assert!(apart >= 89.0, "{name}: the cursor is only {apart:.0} away from its paper");
    }
}

#[test]
fn the_block_cursor_is_not_the_selection() {
    // They are used differently — a band has text over it, a block has text knocked out — so a
    // reader can still tell them apart when they touch, but they may never be the same colour.
    for (name, palette) in every_palette() {
        assert_ne!(palette.cursor(), palette.selection, "{name}: the cursor is the selection");
    }
}

#[test]
fn the_block_cursor_keeps_the_selections_hue() {
    // Stepping towards black or white keeps the hue and loses the tint, so the block has to stay
    // recognisably related: closer to the selection than to its own paper on every palette.
    for (name, palette) in every_palette() {
        let ink = palette.cursor();
        let (to_selection, to_paper) =
            (distance(ink, palette.selection), distance(ink, palette.card));
        assert!(
            to_selection < to_paper,
            "{name}: the cursor is {to_selection:.0} from the selection and {to_paper:.0} from the paper"
        );
    }
}

#[test]
fn the_block_cursor_is_ink_on_a_pale_page() {
    // On a paper the reader reads on, ink is darker than the page. Stated as a direction rather
    // than a hex, so a new pack cannot land a pale grey block on white.
    for (name, palette) in every_palette() {
        if luma(palette.card) < 128.0 {
            continue;
        }
        assert!(
            luma(palette.cursor()) < luma(palette.card),
            "{name}: the cursor is not darker than its paper"
        );
    }
}

#[test]
fn the_switch_uses_the_themes_colour_away_from_its_paper() {
    for (name, palette) in every_palette() {
        let track = palette.switch_on();
        let gap = (luma(track) - luma(palette.card)).abs();
        assert!(gap >= 89.0, "{name}: the on switch is only {gap:.0} from its card");
        let chroma =
            track.r().max(track.g()).max(track.b()) - track.r().min(track.g()).min(track.b());
        assert!(chroma >= 12, "{name}: the on switch lost the theme's colour");
    }
}
