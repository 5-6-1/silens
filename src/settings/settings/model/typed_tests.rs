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
    assert!(back.session.is_empty() && back.last_path.is_none());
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
    assert!(text.contains("界面语言.now = 简体中文"), "{text}");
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

#[test]
fn every_declared_window_field_has_one_shape_and_one_default() {
    let settings = Settings::default();
    let mut keys = std::collections::BTreeSet::new();
    let mut ids = std::collections::BTreeSet::new();
    for field in fields::ALL {
        assert!(keys.insert(field.key), "duplicate key {}", field.key);
        assert!(ids.insert(format!("{:?}", field.id)), "duplicate id {:?}", field.id);
        match (field.kind, fields::read(field, &settings)) {
            (fields::FieldKind::Switch, fields::Value::Bool(_)) => {}
            (fields::FieldKind::Number { min, max, step }, fields::Value::Number(value)) => {
                assert!(min < max && step > 0.0, "{}", field.key);
                assert!((min..=max).contains(&value), "{} default is out of range", field.key);
            }
            (fields::FieldKind::Choice(_), fields::Value::Text(value)) => {
                if let fields::FieldKind::Choice(set) = field.kind {
                    assert!(
                        fields::options(set).contains(&value),
                        "{} default is not one of its options",
                        field.key
                    );
                }
            }
            (fields::FieldKind::Text, fields::Value::Text(_)) => {}
            (kind, value) => panic!("{} has shape {kind:?} but reads as {value:?}", field.key),
        }
    }
}

#[test]
fn a_typed_document_is_normalised_by_the_declared_ranges() {
    let text = format!(
        "{HEADER}\n[Window]\nfont_size = 200\nfont = 9\nbrightness = 50\ntab_width = 0\nsidebar_width = 9999\n"
    );
    let settings = Settings::parse(&text);
    assert_eq!(settings.font_size, 96.0);
    assert_eq!(settings.font, 3);
    assert_eq!(settings.brightness, 20);
    assert_eq!(settings.tab_width, 1);
    assert_eq!(settings.sidebar_width, 480.0);
}

#[test]
fn a_strict_reload_refuses_a_broken_typed_document() {
    let bad = format!("{HEADER}\n[Window]\nwrap = 12\n");
    assert!(Settings::parse_checked(&bad).is_err());
    let good = Settings::default().render();
    let parsed = Settings::parse_checked(&good).expect("a rendered document must reload");
    assert_eq!(parsed.wrap, Settings::default().wrap);
    let legacy = Settings::parse_checked("wrap = true\n").expect("the old format still reloads");
    assert!(legacy.wrap);
}

#[test]
fn the_font_file_row_writes_its_placeholder_and_picker_as_hints() {
    let text = Settings::default().render();
    let document = ConfigDocument::parse(&text);
    assert!(document.errors.is_empty(), "{:?}\n{text}", document.errors);
    let font = document
        .sections
        .iter()
        .flat_map(|section| &section.items)
        .find_map(|item| match item {
            Item::Setting(setting) if setting.key == "字体文件" => Some(setting),
            _ => None,
        })
        .expect("font_file is always described");
    assert_eq!(font.value, SettingValue::Text(String::new()));
    assert_eq!(font.show, Some(crate::i18n::t("settings-font-file-hint")));
    assert_eq!(font.pick, Some(conf::Pick::File));
    assert_eq!(font.filter, Some(crate::i18n::t("settings-font-file-filter")));
    assert_eq!(Settings::parse(&text).font_file, None, "hints never become a value");
}

#[test]
fn the_settings_file_writes_one_read_only_note_per_group_in_order() {
    let text = Settings::default().render();
    let document = ConfigDocument::parse(&text);
    assert!(document.errors.is_empty(), "{:?}\n{text}", document.errors);
    let notes: Vec<&str> = document
        .sections
        .iter()
        .flat_map(|section| &section.items)
        .filter_map(|item| match item {
            Item::Note { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    let mut wanted: Vec<String> =
        super::super::notes::KEYS.iter().map(|key| crate::i18n::t(key)).collect();
    wanted.push(crate::i18n::t("settings-guide"));
    assert_eq!(notes, wanted);
    let appearance = text.find(&wanted[0]).expect("appearance note is written");
    let editor = text.find(&wanted[1]).expect("editor note is written");
    let window = text.find(&wanted[2]).expect("window note is written");
    let keys = text.find(&wanted[3]).expect("keys note is written");
    assert!(appearance < editor && editor < window && window < keys);
    assert!(text[appearance..editor].contains("字号 ="), "字号 is under appearance: {text}");
    assert!(text[editor..window].contains("自动换行 ="), "自动换行 is under editor: {text}");
    assert!(text[window..keys].contains("界面语言 ="), "界面语言 is under window: {text}");
}

#[test]
fn diagnostics_name_every_bad_setting_with_its_own_line() {
    let mut text = Settings::default().render_settings();
    text.push_str("\nwrap = 12\nfont_size = \"big\"\n");
    let problems = crate::settings::settings::diagnose(&text);
    let lines: Vec<usize> = problems.iter().map(|problem| problem.line).collect();
    assert_eq!(lines.len(), 2);
    assert!(lines.iter().all(|line| *line > 0));
    assert_ne!(lines[0], lines[1]);
    let keys: Vec<Option<&str>> = problems.iter().map(|problem| problem.key.as_deref()).collect();
    assert_eq!(keys, vec![Some("wrap"), Some("font_size")]);
    assert!(problems[0].message.contains("`wrap`"));
    assert!(problems[0].message.contains("switch"));
    assert!(problems[1].message.contains("`font_size`"));
    assert!(problems[1].message.contains("number"));
    assert!(
        crate::settings::settings::diagnose(&crate::settings::Settings::default().render())
            .is_empty()
    );
}

#[test]
fn config_for_is_written_as_a_choice_of_public_handlers() {
    let mut settings = Settings::default();
    settings.config_for.insert("md".to_owned(), "Markdown".to_owned());
    settings.config_for.insert("conf".to_owned(), "设置".to_owned());
    let text = settings.render();
    let document = ConfigDocument::parse(&text);
    assert!(document.errors.is_empty(), "{:?}\n{text}", document.errors);
    let row = document
        .sections
        .iter()
        .flat_map(|section| &section.items)
        .find_map(|item| match item {
            Item::Setting(setting) if setting.key == "config_for.md" => Some(setting),
            _ => None,
        })
        .expect("the configured suffix is written");
    let SettingValue::Choice(options) = &row.value else {
        panic!("config_for.md must be a chooser: {:?}", row.value);
    };
    assert_eq!(options, &["Markdown", "只读", "默认", "十六进制"]);
    assert!(!options.contains(&"设置".to_owned()));
    assert_eq!(row.now.as_deref(), Some("Markdown"));
}

#[test]
fn restart_keeps_the_read_only_mapping_written_for_a_plain_suffix() {
    let mut settings = Settings::default();
    settings.config_for.insert("txt".to_owned(), "只读".to_owned());
    settings.config_for.insert("hex".to_owned(), "十六进制".to_owned());
    let text = settings.render();
    let restarted = parse(&text).expect("rendered settings parse on restart");
    assert_eq!(restarted.config_for.get("txt").map(String::as_str), Some("只读"));
    assert_eq!(restarted.config_for.get("hex").map(String::as_str), Some("十六进制"));
}

#[test]
fn legacy_config_for_text_can_select_the_settings_form_for_conf() {
    let text = format!(
        "{HEADER}\n[Session]\nconfig_for.md = \"Markdown\"\nconfig_for.csv = \"表格\"\nconfig_for.conf = \"设置\"\n"
    );
    let document = ConfigDocument::parse(&text);
    assert!(document.errors.is_empty(), "{:?}\n{text}", document.errors);
    assert!(parse(&text).is_some(), "legacy typed config_for text is still accepted");
    let settings = Settings::parse(&text);
    assert_eq!(settings.config_for.get("md").map(String::as_str), Some("Markdown"));
    assert_eq!(settings.config_for.get("csv").map(String::as_str), Some("表格"));
    assert_eq!(settings.config_for.get("conf").map(String::as_str), Some("设置"));
    let mut edited = Settings::default();
    assert!(edited.set("config_for.log", "默认").is_ok());
    assert_eq!(edited.config_for.get("log").map(String::as_str), Some("默认"));
    assert!(edited.set("config_for.conf", "设置").is_ok());
    assert_eq!(edited.config_for.get("conf").map(String::as_str), Some("设置"));
}

#[test]
fn generated_configuration_heading_follows_the_ui_language_without_session_rows() {
    for (locale, configuration) in
        [(crate::i18n::Locale::ZhHans, "配置"), (crate::i18n::Locale::En, "Configuration")]
    {
        let settings = Settings::default_for(locale);
        let text = crate::i18n::with_locale(locale, || settings.render());
        assert!(text.contains(&format!("\n[{configuration}]\n")), "{text}");
        assert!(
            !text.contains("session") && !text.contains("last_path") && !text.contains("mount")
        );
        assert_eq!(Settings::parse(&text).lang, settings.lang);
    }
}

#[test]
fn view_state_persists_without_being_written_back_into_the_settings_file() {
    let dir = std::env::temp_dir().join(format!("silens-view-state-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.conf");
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        crate::settings::settings::with_test_path(path.clone(), || {
            let settings = Settings {
                font_size: 23.0,
                wrap: true,
                theme: "dark".to_owned(),
                brightness: -3,
                session: vec!["notes.md\tEdit\tMarkdown\t".to_owned()],
                last_path: Some(std::path::PathBuf::from(r"C:\docs\notes.md")),
                mount: vec!["dark".to_owned()],
                ..Settings::default()
            };
            settings.save();
            let main = std::fs::read_to_string(&path).unwrap();
            let view = std::fs::read_to_string(dir.join("view.conf")).unwrap();
            assert!(!main.contains("Font size"), "{main}");
            assert!(!main.contains("Wrap lines = true"), "{main}");
            // The keyboard list may name the Wrap action, but the quick toggle lives only in view.conf.
            assert!(main.contains("Wrap lines = none"), "{main}");
            assert!(main.contains("Tab width = 4"), "{main}");
            assert!(main.contains("Toolbar buttons = \"\""), "{main}");
            assert!(view.contains("Size = 23"), "{view}");
            assert!(view.contains("Wrap lines = true"), "{view}");
            assert!(view.contains("Theme.now = Dark"), "{view}");
            assert!(view.contains("session = [\"notes.md\\tEdit\\tMarkdown\\t\"]"), "{view}");
            let back = Settings::try_load().expect("both halves load");
            assert_eq!(back.font_size, 23.0);
            assert!(back.wrap);
            assert_eq!(back.theme, "dark");
            assert_eq!(back.brightness, -3);
            assert_eq!(back.session, settings.session);
            assert_eq!(back.last_path, settings.last_path);
            assert_eq!(back.mount, settings.mount);
            back.save_view();
            assert_eq!(std::fs::read_to_string(&path).unwrap(), main);
            let mut changed = back.clone();
            changed.brightness = 4;
            changed.save_view();
            assert_eq!(Settings::try_load().unwrap().brightness, 4);
            assert_eq!(std::fs::read_to_string(&path).unwrap(), main);
        });
    });
    let _ = std::fs::remove_dir_all(&dir);
}
