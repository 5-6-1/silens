//! The colour table answers both directions: what a pack writes is what `theme` reads, and a
//! colour read back can be written down again unchanged.

use super::*;
use egui::Color32;

#[test]
fn every_name_reads_back_and_writes_through() {
    for base in [Palette::light(), Palette::dark()] {
        for (name, colour) in entries(&base) {
            assert_eq!(get(&base, name), Some(colour), "{name} did not read back");
        }
        // A colour written over one name moves that name and nothing else.
        let mut changed = base;
        assert!(set(&mut changed, "syntax_keyword", Color32::from_rgb(1, 2, 3)));
        assert_eq!(
            get(&changed, "syntax_keyword"),
            Some(Color32::from_rgb(1, 2, 3)),
            "the one name that changed"
        );
        assert_eq!(get(&changed, "card"), Some(base.card), "a neighbour did not move");
    }
}

#[test]
fn the_old_aliases_land_on_the_names_the_table_lists() {
    let base = Palette::dark();
    for (alias, canonical) in [("bg", "card"), ("panel", "chrome"), ("fg", "text")] {
        assert_eq!(get(&base, alias), get(&base, canonical), "{alias}");
        let mut changed = base;
        assert!(set(&mut changed, alias, Color32::from_rgb(9, 9, 9)), "{alias}");
        assert_eq!(get(&changed, canonical), Some(Color32::from_rgb(9, 9, 9)), "{alias}");
    }
}

#[test]
fn an_unknown_name_says_so_instead_of_being_ignored() {
    let mut palette = Palette::dark();
    assert_eq!(get(&palette, "nonsense"), None);
    assert!(!set(&mut palette, "nonsense", Color32::RED), "a typo must be reported");
}

/// The table exists so a caller can name every colour: a field with no row would be a colour
/// nobody can read.
#[test]
fn the_table_covers_the_whole_palette() {
    let names: Vec<&str> = entries(&Palette::dark()).into_iter().map(|(name, _)| name).collect();
    for expected in [
        "chrome",
        "card",
        "border",
        "border_soft",
        "text",
        "text2",
        "text3",
        "accent",
        "accent_soft",
        "link",
        "selection",
        "hover",
        "pressed",
        "close_hover",
        "line_band",
        "guide",
        "gutter",
        "error",
        "syntax_keyword",
        "syntax_string",
        "syntax_number",
        "syntax_comment",
        "syntax_function",
        "syntax_kind",
    ] {
        assert!(names.contains(&expected), "{expected} missing from the table");
    }
}
