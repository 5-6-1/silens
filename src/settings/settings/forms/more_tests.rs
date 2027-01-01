//! Two more checks on the settings file: the whole-file load default and the appearance
//! round trip. Split out of `settings.rs` to keep that file inside its line budget.

use super::Settings;

#[test]
fn the_whole_file_load_is_on_unless_the_file_says_otherwise() {
    assert!(Settings::default().auto_load_large, "the reader asked for it on by default");
    assert!(Settings::parse("theme = system").auto_load_large);
    assert!(!Settings::parse("auto_load_large = false").auto_load_large);
}

#[test]
fn section_headings_are_a_courtesy_the_reader_skips() {
    // A file written by this version, and one written before sections existed, must load the
    // same values: the headings are for a human reading the file, not for the parser.
    let sectioned = "[window]\nfont_size = 15\nwrap = true\n\n[session]\nlast_path = C:\\a.txt\n";
    let flat = "font_size = 15\nwrap = true\nlast_path = C:\\a.txt\n";
    let a = Settings::parse(sectioned);
    let b = Settings::parse(flat);
    assert_eq!(a.font_size, b.font_size);
    assert!(a.wrap && b.wrap);
    assert_eq!(a.last_path, b.last_path);
}

#[test]
fn a_pack_and_an_offset_survive_a_round_trip() {
    let settings = Settings {
        theme_pack: true,
        theme_name: "dracula".to_owned(),
        brightness: -7,
        ..Settings::default()
    };
    let reread = Settings::parse(&settings.render());
    assert!(reread.theme_pack);
    assert_eq!(reread.theme_name, "dracula");
    assert_eq!(reread.brightness, -7);
}

#[test]
fn an_empty_pack_name_stays_empty_and_a_named_pack_from_before_the_switch_stays_enabled() {
    let empty = Settings::parse("theme_name = \n");
    assert!(empty.theme_name.is_empty());
    assert!(!empty.theme_pack);
    let reread = Settings::parse(&Settings::default().render());
    assert!(reread.theme_name.is_empty());
    assert!(!reread.theme_pack);
    assert_eq!(reread.brightness, Settings::default().brightness);
    let legacy = Settings::parse("theme_name = dracula\n");
    assert!(legacy.theme_pack, "a named pack without a switch keeps the pack in use");
    assert_eq!(legacy.theme_name, "dracula");
    let off = Settings::parse("theme_pack = false\ntheme_name = dracula\n");
    assert!(!off.theme_pack, "an explicit switch wins over the legacy name rule");
}
