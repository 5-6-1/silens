use super::*;

#[test]
fn a_whole_document_keeps_notes_order_and_every_shape() {
    let source = "\
# kept\n\
[Appearance]\n\
## Choose how the window looks.\n\
theme = [\"dark\", \"light\"]\n\
theme.now = dark\n\
wrap = true\n\
size = 16 # points\n\
size.min = 10\n\
size.max = 40\n\
size.step = 1\n\
size.unit = \"pt\"\n\
font = \"Maple Mono\"\n\
font.show = \"Type a family\"\n\
save = ctrl+s\n\
";
    let doc = ConfigDocument::parse(source);
    assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    let section = doc.section("Appearance").unwrap();
    assert!(matches!(section.items[0], Item::Note { .. }));
    let settings: Vec<&Setting> = section
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Setting(setting) => Some(setting.as_ref()),
            _ => None,
        })
        .collect();
    let keys: Vec<&str> = settings.iter().map(|setting| setting.key.as_str()).collect();
    assert_eq!(keys, ["theme", "wrap", "size", "font", "save"]);
    assert_eq!(settings[0].value, SettingValue::Choice(vec!["dark".into(), "light".into()]));
    assert_eq!(settings[0].now.as_deref(), Some("dark"));
    assert_eq!(settings[1].value, SettingValue::Bool(true));
    assert_eq!(settings[2].value, SettingValue::Number(16.0));
    assert_eq!(
        (settings[2].min, settings[2].max, settings[2].step),
        (Some(10.0), Some(40.0), Some(1.0))
    );
    assert_eq!(settings[2].unit.as_deref(), Some("pt"));
    assert_eq!(doc.literal(settings[2]), "16");
    assert_eq!(settings[3].value, SettingValue::Text("Maple Mono".into()));
    assert_eq!(settings[4].value, SettingValue::Keys(vec!["ctrl+s".into()]));
    assert_eq!(doc.section("Missing"), None);
    assert!(source.starts_with(doc.source()));
}

#[test]
fn a_change_replaces_only_the_literal_and_keeps_everything_else() {
    let source = "[Appearance]\r\n# keep me\r\ntheme = [\"dark\", \"light\"] # pick\r\ntheme.now = dark\r\nsize = 16\r\n";
    let doc = ConfigDocument::parse(source);
    assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    let theme = doc
        .section("Appearance")
        .unwrap()
        .items
        .iter()
        .find_map(|item| match item {
            Item::Setting(setting) => Some(setting.as_ref()),
            _ => None,
        })
        .expect("expected a setting");
    let next = doc.with_literal(theme, "[\"light\", \"dark\"]");
    assert_eq!(next, source.replacen("[\"dark\", \"light\"]", "[\"light\", \"dark\"]", 1));
    let reparsed = ConfigDocument::parse(&next);
    assert!(reparsed.errors.is_empty(), "{:?}", reparsed.errors);
    let theme = reparsed
        .section("Appearance")
        .unwrap()
        .items
        .iter()
        .find_map(|item| match item {
            Item::Setting(setting) => Some(setting.as_ref()),
            _ => None,
        })
        .expect("the theme setting");
    assert_eq!(theme.now.as_deref(), Some("dark"));
}

#[test]
fn quoted_text_round_trips_escapes_and_array_choices_round_trip_quotes() {
    let original = "a \"quote\", a \\ and\na tab\there";
    let literal = SettingValue::Text(original.into()).literal();
    assert_eq!(literal, "\"a \\\"quote\\\", a \\\\ and\\na tab\\there\"");
    let doc = ConfigDocument::parse(&format!("[T]\ntext = {literal}\n"));
    assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    let text = match &doc.section("T").unwrap().items[0] {
        Item::Setting(setting) => setting.value.clone(),
        _ => panic!("expected a setting"),
    };
    assert_eq!(text, SettingValue::Text(original.into()));
    let choice = SettingValue::Choice(vec!["a\"b".into(), "c\\d".into()]);
    let parsed =
        ConfigDocument::parse(&format!("[T]\nchoice = {}\nchoice.now = none\n", choice.literal()));
    assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
    match &parsed.section("T").unwrap().items[0] {
        Item::Setting(setting) => {
            assert_eq!(setting.value, choice);
            assert_eq!(setting.now, None);
        }
        _ => panic!("expected a setting"),
    }
}

#[test]
fn the_same_option_twice_and_an_empty_choice_are_errors() {
    for source in ["[T]\nchoice = []\n", "[T]\nchoice = [\"a\", \"a\"]\n"] {
        let doc = ConfigDocument::parse(source);
        assert!(!doc.errors.is_empty(), "accepted: {source}");
        assert!(doc.sections[0].items.is_empty(), "kept: {source}");
    }
    let bad_now = ConfigDocument::parse("[T]\nchoice = [\"a\"]\nchoice.now = b\n");
    assert_eq!(bad_now.errors.len(), 1);
    assert!(bad_now.errors[0].message.contains("not an option"));
    assert!(bad_now.section("T").unwrap().items.is_empty());
}

#[test]
fn numbers_bounds_and_attributes_do_not_silently_pass() {
    let cases = [
        ("[T]\nn = 1\nn.min = 5\n", "below"),
        ("[T]\nn = 5\nn.min = 10\nn.max = 3\n", "greater"),
        ("[T]\nn = 5\nn.step = 0\n", "greater than zero"),
        ("[T]\nn = \"5\"\nn.min = 1\n", "only applies to a number"),
        ("[T]\nflag = true\nflag.now = yes\n", "only applies to a choice"),
        ("[T]\npath = \"x\"\npath.filter = \"*.md\"\n", "together with"),
        ("[T]\npath = \"x\"\npath.pick = many\n", "file or folder"),
    ];
    for (source, expected) in cases {
        let doc = ConfigDocument::parse(source);
        assert!(!doc.errors.is_empty(), "accepted: {source}");
        assert!(
            doc.errors.iter().any(|error| error.message.contains(expected)),
            "{source} -> {:?}",
            doc.errors
        );
        assert!(doc.section("T").unwrap().items.is_empty(), "kept: {source}");
    }
    let good = ConfigDocument::parse(
        "[T]\nn = -2.5\nn.min = -10\nn.max = 10\nn.step = 0.5\npath = \"\"\npath.pick = file\npath.filter = \"*.md\"\n",
    );
    assert!(good.errors.is_empty(), "{:?}", good.errors);
    assert_eq!(good.section("T").unwrap().items.len(), 2);
    assert_eq!(SettingValue::Number(-2.5).literal(), "-2.5");
    assert_eq!(SettingValue::Number(16.0).literal(), "16");
}

#[test]
fn shortcuts_accept_both_spellings_and_text_must_be_quoted() {
    let doc = ConfigDocument::parse(
        "[Keys]\nfirst = ctrl+shift+s\nsecond = ctrl-shift-s\nthird = ctrl+s, ctrl+shift+s\nfifth = \"ctrl+s\"\n",
    );
    assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    let values: Vec<&SettingValue> = doc
        .section("Keys")
        .unwrap()
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Setting(setting) => Some(&setting.value),
            _ => None,
        })
        .collect();
    assert_eq!(values[0], &SettingValue::Keys(vec!["ctrl+shift+s".into()]));
    assert_eq!(values[1], &SettingValue::Keys(vec!["ctrl+shift+s".into()]));
    assert_eq!(values[2], &SettingValue::Keys(vec!["ctrl+s".into(), "ctrl+shift+s".into()]));
    assert_eq!(values[3], &SettingValue::Text("ctrl+s".into()));
    for source in ["[T]\ntext = two words\n", "[T]\ntext = save\n"] {
        let unquoted = ConfigDocument::parse(source);
        assert!(unquoted.errors[0].message.contains("must be quoted"), "{:?}", unquoted.errors);
    }
}

#[test]
fn comments_inside_quotes_are_text_and_unknown_keys_and_dot_names_survive() {
    let source = "[T]\nnote = \"a # b\" # real comment\nfuture.key = \"kept\" # not ours\n";
    let doc = ConfigDocument::parse(source);
    assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    let items = &doc.section("T").unwrap().items;
    match &items[0] {
        Item::Setting(setting) => assert_eq!(setting.value, SettingValue::Text("a # b".into())),
        _ => panic!("expected a setting"),
    }
    assert!(matches!(&items[1], Item::Comment { text, .. } if text == "# real comment"));
    match &items[2] {
        Item::Setting(setting) => assert_eq!(setting.key, "future.key"),
        _ => panic!("expected a setting"),
    }
    assert!(matches!(&items[3], Item::Comment { text, .. } if text == "# not ours"));
    assert_eq!(doc.literal(&items[2].clone().into_setting()), "\"kept\"");
}

#[test]
fn broken_lines_report_their_numbers_and_bad_settings_disappear() {
    let doc = ConfigDocument::parse(
        "stray = 1\n[T]\norphan.now = x\ngood = 1\ngood = 2\nbroken\nbad = \"unclosed\n",
    );
    let lines: Vec<usize> = doc.errors.iter().map(|error| error.line).collect();
    assert_eq!(lines, vec![1, 5, 6, 7]);
    assert_eq!(doc.section("T").unwrap().items.len(), 2);
    assert!(
        doc.section("T")
            .unwrap()
            .items
            .iter()
            .any(|item| matches!(item, Item::Setting(setting) if setting.key == "orphan.now"))
    );
    assert!(
        doc.sections
            .iter()
            .flat_map(|section| &section.items)
            .any(|item| matches!(item, Item::Setting(setting) if setting.key == "good"))
    );
}

#[test]
fn an_edited_document_saves_atomically_with_unknown_lines_intact() {
    let source = "# my choices\n[General]\nwrap = false # keep this thought\nfuture.rule = \"still here\"\n[Keys]\nsave = ctrl+s\n";
    let doc = ConfigDocument::parse(source);
    assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    let wrap = doc
        .section("General")
        .unwrap()
        .items
        .iter()
        .find_map(|item| match item {
            Item::Setting(setting) => Some(setting.as_ref()),
            _ => None,
        })
        .expect("expected a setting");
    let next = doc.with_literal(wrap, "true");
    let path = std::env::temp_dir().join(format!("silens-conf-{}.conf", std::process::id()));
    let _ = std::fs::remove_file(&path);
    ConfigDocument::parse(&next).write_atomic(&path).expect("write");
    let saved = std::fs::read_to_string(&path).expect("read");
    assert_eq!(saved, next);
    assert!(saved.contains("# keep this thought"));
    assert!(saved.contains("future.rule = \"still here\""));
    let reparsed = ConfigDocument::parse(&saved);
    assert!(reparsed.errors.is_empty(), "{:?}", reparsed.errors);
    let wrap = reparsed
        .section("General")
        .unwrap()
        .items
        .iter()
        .find_map(|item| match item {
            Item::Setting(setting) => Some(setting.as_ref()),
            _ => None,
        })
        .expect("expected a setting");
    assert_eq!(wrap.value, SettingValue::Bool(true));
    assert!(
        !path
            .with_file_name(format!(".{}.tmp", path.file_name().unwrap().to_str().unwrap()))
            .exists()
    );
    let _ = std::fs::remove_file(&path);
}

#[test]
fn natural_names_bare_choices_default_and_hover_text_are_read_as_written() {
    let source = "\
[外观]
主题 = [跟随系统, 亮色, 暗色]
主题.now = 跟随系统
主题.hint = \"重启后仍然生效\"
主题.default = 亮色
字号 = 13
字号.min = 6
字号.max = 96
字号.unit = px
字号.default = 13
开关 = true
开关.default = false
字体 = \"Maple Mono\"
字体.default = \"Maple Mono NF\"
另存为... = ctrl-shift-s
";
    let doc = ConfigDocument::parse(source.replace("\\\"", "\"").as_str());
    assert!(doc.errors.is_empty(), "{:?}", doc.errors);
    let items = &doc.section("外观").unwrap().items;
    let settings: Vec<&Setting> = items
        .iter()
        .filter_map(|item| match item {
            Item::Setting(setting) => Some(setting.as_ref()),
            _ => None,
        })
        .collect();
    let names: Vec<&str> = settings.iter().map(|setting| setting.key.as_str()).collect();
    assert_eq!(names, ["主题", "字号", "开关", "字体", "另存为..."]);
    let theme = settings[0];
    assert_eq!(
        theme.value,
        SettingValue::Choice(vec!["跟随系统".into(), "亮色".into(), "暗色".into()])
    );
    assert_eq!(theme.now.as_deref(), Some("跟随系统"));
    assert_eq!(theme.hint(), Some("重启后仍然生效"));
    assert_eq!(theme.default(), Some("亮色"));
    assert_eq!(theme.value.literal(), "[跟随系统, 亮色, 暗色]");
    assert_eq!(settings[1].default(), Some("13"));
    assert_eq!(settings[1].unit.as_deref(), Some("px"));
    assert_eq!(settings[2].default(), Some("false"));
    assert_eq!(settings[3].default(), Some("Maple Mono NF"));
    assert_eq!(settings[4].value, SettingValue::Keys(vec!["ctrl+shift+s".into()]));
}

trait IntoSetting {
    fn into_setting(self) -> Setting;
}

impl IntoSetting for Item {
    fn into_setting(self) -> Setting {
        match self {
            Item::Setting(setting) => *setting,
            _ => panic!("not a setting"),
        }
    }
}
