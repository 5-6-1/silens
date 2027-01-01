use super::*;
use crate::i18n::{Locale, with_locale};

#[test]
fn an_english_file_is_written_in_english_and_reads_back_in_chinese() {
    let settings = Settings {
        font_size: 17.5,
        theme: "dark".to_owned(),
        lang: "en".to_owned(),
        theme_pack: true,
        theme_name: "Material Oceanic".to_owned(),
        renderer: "wgpu".to_owned(),
        ..Settings::default()
    };
    let text = with_locale(Locale::En, || settings.render());
    let size_hint = with_locale(Locale::En, || crate::i18n::t("settings-hint-font_size"));
    let size_hint = crate::configure::conf::quote(&size_hint);
    assert!(
        text.contains(&format!(
            "Size = 17.5\nSize.hint = {size_hint}\nSize.min = 6\nSize.max = 96\nSize.step = 1\nSize.unit = \"px\""
        )),
        "{text}"
    );
    assert!(text.contains("Theme = [Follow the system, Light, Dark]\nTheme.now = Dark"), "{text}");
    assert!(text.contains("Enable theme pack = true"), "{text}");
    assert!(text.contains("Theme pack = \"Material Oceanic\""), "{text}");
    assert!(text.contains("Renderer.now = wgpu"), "{text}");
    assert!(text.contains("Interface language.now = English"), "{text}");
    assert!(!text.contains("font_size") && !text.contains("theme_name"), "{text}");
    let back = with_locale(Locale::ZhHans, || Settings::parse(&text));
    assert_eq!(back.font_size, 17.5);
    assert_eq!(back.theme, "dark");
    assert_eq!(back.lang, "en");
    assert!(back.theme_pack);
    assert_eq!(back.theme_name, "Material Oceanic");
    assert_eq!(back.renderer, "wgpu");
}

#[test]
fn every_translated_name_finds_its_own_field_and_no_other() {
    for locale in i18n::ALL.iter().copied().chain(std::iter::once(Locale::En)) {
        let mut seen = std::collections::BTreeSet::new();
        for field in fields::ALL {
            let word = label(field, locale);
            assert!(seen.insert(word.clone()), "duplicate field word {word:?} in {locale:?}");
            assert_eq!(find(&word).map(|found| found.id), Some(field.id), "{word:?}");
        }
    }
}

#[test]
fn a_theme_pack_without_a_selection_stays_empty_and_the_switch_stays_off() {
    let text = with_locale(Locale::En, || Settings::default().render());
    assert!(text.contains("Enable theme pack = false\n"), "{text}");
    assert!(text.contains("Theme pack = \"\"\n"), "{text}");
    assert!(text.contains("Theme pack.hint = "), "{text}");
    let back = Settings::parse(&text);
    assert!(!back.theme_pack);
    assert!(back.theme_name.is_empty());
    let chosen = with_locale(Locale::En, || {
        Settings { theme_pack: true, theme_name: "my pack".to_owned(), ..Settings::default() }
            .render()
    });
    assert!(chosen.contains("Enable theme pack = true"), "{chosen}");
    assert!(chosen.contains("Theme pack = \"my pack\""), "{chosen}");
    let back = Settings::parse(&chosen);
    assert!(back.theme_pack);
    assert_eq!(back.theme_name, "my pack");
}

#[test]
fn english_option_codes_and_old_key_names_still_load() {
    let legacy =
        "# silens settings v2\n[Window]\ntheme = \"dark\"\nlang = \"en\"\nrenderer = \"wgpu\"\n";
    let settings = Settings::parse(legacy);
    assert_eq!(settings.theme, "dark");
    assert_eq!(settings.lang, "en");
    assert_eq!(settings.renderer, "wgpu");
}

#[test]
fn a_handwritten_flat_file_reads_the_localized_sidebar_width() {
    let field = fields::ALL
        .iter()
        .find(|field| field.id == FieldId::SidebarWidth)
        .unwrap();
    for locale in i18n::ALL.iter().copied().chain(std::iter::once(Locale::En)) {
        let word = label(field, locale);
        let settings = Settings::parse(&format!("{word} = 300\n"));
        assert_eq!(settings.sidebar_width, 300.0, "{word:?} in {locale:?}");
    }
    assert_eq!(Settings::parse("sidebar_width = 300\n").sidebar_width, 300.0);
    assert_eq!(Settings::parse("侧栏宽度 = 9999\n").sidebar_width, 480.0, "shared upper clamp");
    assert_eq!(Settings::parse("侧栏宽度 = 0\n").sidebar_width, 140.0, "shared lower clamp");
    assert_eq!(Settings::parse("侧栏宽度 = abc\n").sidebar_width, 240.0, "bad number ignored");
    assert_eq!(Settings::parse("侧栏宽度 = NaN\n").sidebar_width, 240.0, "non-finite ignored");
}
