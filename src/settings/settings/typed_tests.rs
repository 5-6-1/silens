use super::*;

#[test]
fn the_default_file_is_a_valid_document_and_survives_a_round_trip() {
    let settings = Settings::default();
    let text = settings.render();
    let document = ConfigDocument::parse(&text);
    assert!(document.errors.is_empty(), "{:?}\n{text}", document.errors);
    assert!(text.starts_with(HEADER));
    let back = Settings::parse(&text);
    assert_eq!(back.render(), text);
}

#[test]
fn every_shape_comes_back_after_writing() {
    let mut settings = Settings {
        font_size: 17.5,
        font: 2,
        wrap: true,
        auto_load_large: false,
        mica: true,
        tab_width: 6,
        indent_tabs: true,
        theme: "dark".to_owned(),
        theme_name: Some("my pack".to_owned()),
        lang: "zh-Hans".to_owned(),
        brightness: -7,
        renderer: "wgpu".to_owned(),
        software_adapter: true,
        font_file: Some(r"C:\字体 files\Maple Mono.ttf".to_owned()),
        sidebar_open: false,
        sidebar_width: 318.5,
        tools: vec!["save".to_owned(), "undo".to_owned()],
        session: vec![
            r"C:\docs\one.md	Edit	Markdown	".to_owned(),
            r#"D:\two "quoted".txt"#.to_owned(),
        ],
        last_path: Some(std::path::PathBuf::from(r"C:\docs\one.md")),
        mount: vec!["loose".to_owned(), "dark".to_owned()],
        ..Settings::default()
    };
    settings.typography.insert("Markdown".to_owned(), "size=19".to_owned());
    settings.syntax.insert("txt".to_owned(), "Markdown".to_owned());
    settings.config_for.insert("md".to_owned(), "Markdown".to_owned());
    settings
        .rule
        .insert("md".to_owned(), [("outline".to_owned(), 0.0), ("wrap".to_owned(), 1.0)].into());
    settings.keys.insert("save".to_owned(), "ctrl+shift+s".to_owned());
    settings.key_mode = crate::settings::KeyMode::Helix;

    let text = settings.render();
    let document = ConfigDocument::parse(&text);
    assert!(document.errors.is_empty(), "{:?}\n{text}", document.errors);
    let back = Settings::parse(&text);
    assert_eq!(back.font_size, 17.5);
    assert_eq!(back.font, 2);
    assert!(back.wrap && back.mica && back.indent_tabs && back.software_adapter);
    assert!(!back.auto_load_large && !back.sidebar_open);
    assert_eq!(back.tab_width, 6);
    assert_eq!(back.theme, "dark");
    assert_eq!(back.lang, "zh-Hans");
    assert_eq!(back.theme_name.as_deref(), Some("my pack"));
    assert_eq!(back.brightness, -7);
    assert_eq!(back.renderer, "wgpu");
    assert_eq!(back.font_file.as_deref(), Some(r"C:\字体 files\Maple Mono.ttf"));
    assert_eq!(back.sidebar_width, 318.5);
    assert_eq!(back.tools, ["save", "undo"]);
    assert_eq!(back.session, settings.session);
    assert_eq!(back.last_path, settings.last_path);
    assert_eq!(back.mount, settings.mount);
    assert_eq!(back.typography, settings.typography);
    assert_eq!(back.syntax, settings.syntax);
    assert_eq!(back.config_for, settings.config_for);
    assert_eq!(back.rule, settings.rule);
    assert_eq!(back.keys, settings.keys);
    assert_eq!(back.key_mode, crate::settings::KeyMode::Helix);
}

#[test]
fn the_language_default_keeps_its_tag_through_a_round_trip() {
    let settings = Settings::default_for(crate::i18n::Locale::ZhHans);
    let text = settings.render();
    assert!(text.contains("lang.now = \"zh-Hans\""), "{text}");
    assert_eq!(Settings::parse(&text).lang, "zh-Hans");
}

#[test]
fn a_broken_typed_file_is_not_read_as_the_old_format() {
    let text = format!("{HEADER}\n[Window]\nwrap = not-a-switch\n");
    assert!(parse(&text).is_none());
    assert!(!Settings::parse(&text).wrap);
}

#[test]
fn an_unknown_key_survives_a_load_and_save() {
    let text = format!("{HEADER}\n[Window]\nwrap = true\nfuture_key = 12\n");
    let settings = Settings::parse(&text);
    assert!(settings.wrap);
    let doc = ConfigDocument::parse(&text);
    assert_eq!(doc.sections[0].items.len(), 2);
    assert!(Settings::parse(&settings.render()).wrap);
}
