//! Repair keeps every readable row, drops what cannot be read and writes the complete document.

use crate::i18n::Locale;
use crate::settings::Settings;

fn repaired(text: &str) -> String {
    crate::i18n::with_locale(Locale::En, || Settings::repair_document(text))
}

fn loaded(text: &str) -> Settings {
    Settings::parse_checked(text).expect("repaired text loads strictly")
}

#[test]
fn a_complete_document_comes_back_unchanged() {
    crate::i18n::with_locale(Locale::En, || {
        let settings = Settings { tab_width: 9, indent_tabs: true, ..Settings::default() };
        let complete = settings.render_settings();
        let repaired = Settings::repair_document(&complete);
        assert_eq!(repaired, complete);
        assert_eq!(Settings::repair_document(&repaired), complete);
    });
}

#[test]
fn damaged_rows_are_dropped_and_the_readable_ones_kept() {
    crate::i18n::with_locale(Locale::En, || {
        let settings =
            Settings { tab_width: 9, indent_tabs: true, mica: true, ..Settings::default() };
        let mut file = settings.render_settings();
        assert!(file.contains("Mica background = true"), "{file}");
        file = file.replacen("Mica background = true", "Mica background = 7", 1);
        file = file.replacen("Renderer.now = auto", "Renderer.now = quantum", 1);
        assert!(file.contains("Mica background = 7"));
        assert!(file.contains("Renderer.now = quantum"));
        file.push_str("\nnot a setting at all\n[unclosed\nmystery_option = 5\n");

        let repaired = Settings::repair_document(&file);
        let parsed = loaded(&repaired);
        assert_eq!(parsed.tab_width, 9, "a readable row survives its broken neighbours");
        assert!(parsed.indent_tabs);
        assert!(!parsed.mica, "a damaged switch falls back to its default");
        assert_eq!(parsed.renderer, "auto", "a damaged .now attribute is dropped, the base row stays");
        assert!(!repaired.contains("mystery_option"), "an unknown key is not written back");
        assert!(!repaired.contains("quantum"));
        assert!(!repaired.contains("not a setting"));
        assert!(!repaired.contains("Mica background = 7"));
        assert!(repaired.contains("Mica background = false"), "every field is written back:\n{repaired}");
    });
}

#[test]
fn a_damaged_header_still_reads_the_rows() {
    crate::i18n::with_locale(Locale::En, || {
        let complete = Settings::default().render_settings();
        let mut file = complete.clone();
        file = file.replacen("Tab width = 4", "Tab width = 7", 1);
        let header = crate::configure::conf::TYPED_HEADER;
        file = file.replacen(header, "# broken header", 1);
        let repaired = Settings::repair_document(&file);
        assert!(repaired.starts_with(header));
        assert_eq!(loaded(&repaired).tab_width, 7);
    });
}

#[test]
fn an_old_flat_file_becomes_a_complete_document() {
    let old = "font_size = 15\nwrap = true\ntheme = dark\ntab_width = 2\n\
               typography.Markdown = size=19,bogus=3\nrule.txt.nonsense = 3\n\
               key.retired-action = ctrl+q\nnot a setting\n";
    let repaired = repaired(old);
    assert!(repaired.starts_with(crate::configure::conf::TYPED_HEADER));
    let parsed = loaded(&repaired);
    assert_eq!(parsed.tab_width, 2);
    assert!(repaired.contains("Load large files whole = true"), "a missing field returns to its default");
    assert!(repaired.contains("key.mode.now = \"normal\""));
    assert!(repaired.contains("typography.Markdown = \"v=2,size=19\""), "{repaired}");
    for stale in ["nonsense", "retired-action", "not a setting"] {
        assert!(!repaired.contains(stale), "{stale} survived:\n{repaired}");
    }
}
