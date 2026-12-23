//! The built-in packs, checked where a reader would notice them: the page, the caret and the
//! selection, plus the names an older settings file may still carry.

use super::*;

/// A settings file can name a pack the family no longer ships; it must still find colours rather
/// than drop to the base palette.
#[test]
fn a_retired_pack_name_still_finds_its_colours() {
    for (old, current) in [
        ("Material Ocean", "Material Oceanic"),
        ("Material Palenight Contrast", "Material Palenight"),
        ("Material Lighter Contrast", "Material Lighter"),
    ] {
        let found = overrides(old);
        assert!(!found.is_empty(), "{old} found no colours");
        assert_eq!(found, overrides(current), "{old} should read as {current}");
    }
    assert!(overrides("no-such-pack-at-all").is_empty());
}

/// A pack has to reach the palette, not merely parse: the three colours a reader recognises (page,
/// caret, selection) come out as the plugin's own hexes.
#[test]
fn a_pack_paints_the_plugin_scheme() {
    let cases = [
        ("Material Oceanic", "dark", 0x263238, 0xFFCC00, 0x314549),
        ("Material Palenight", "dark", 0x292D3E, 0xFFCC00, 0x424865),
        ("Material Lighter", "light", 0xFAFAFA, 0x272727, 0xCCEAE7),
        ("Material Volcano", "dark", 0x200000, 0x00BCD4, 0x700000),
    ];
    for (pack, mode, card, accent, selection) in cases {
        let palette = resolve(&choice(mode, Some(pack), 0));
        let rgb =
            |value: u32| Color32::from_rgb((value >> 16) as u8, (value >> 8) as u8, value as u8);
        assert_eq!(palette.card, rgb(card), "{pack} painted the wrong page");
        assert_eq!(palette.accent, rgb(accent), "{pack} painted the wrong caret");
        assert_eq!(palette.selection, rgb(selection), "{pack} painted the wrong selection");
    }
}

fn choice(theme: &str, pack: Option<&str>, brightness: i32) -> Choice {
    Choice { theme: theme.to_owned(), pack: pack.map(str::to_owned), brightness }
}

#[test]
fn the_material_light_default_has_readable_ink() {
    let palette = resolve(&choice("light", None, 0));
    for ink in [palette.text, palette.text2, palette.text3] {
        assert!(super::super::readable::contrast(ink, palette.card) >= 4.5);
    }
}
