use super::draft::Draft;
use super::fields::{self, FieldId};
use super::{Settings, words};
use crate::configure::conf::{ConfigDocument, Item, SettingValue};
use crate::i18n::Locale;

fn source() -> String {
    Settings::default_for(Locale::En).render()
}

fn line_of(document: &ConfigDocument, id: FieldId) -> usize {
    let field = fields::ALL.iter().find(|field| field.id == id).unwrap();
    let key = words::label(field, crate::i18n::current());
    document
        .sections
        .iter()
        .flat_map(|section| &section.items)
        .find_map(|item| match item {
            Item::Setting(setting) if setting.key == key => Some(setting.line),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no row named {key}"))
}

#[test]
fn changing_a_literal_leaves_the_rest_of_the_file_byte_for_byte() {
    let mut initial = source();
    let header_end = initial.find('\n').expect("header line") + 1;
    initial.insert_str(header_end, "# my comment\n");
    let mut draft = Draft::new(initial.clone());
    let line = line_of(&draft.document(), FieldId::FontSize);
    assert!(draft.set_literal(line, "17"));
    assert!(!draft.set_literal(line, "17"));
    let before: Vec<_> = initial.lines().collect();
    let after: Vec<_> = draft.text().lines().collect();
    assert_eq!(before.len(), after.len());
    for (index, (old, new)) in before.iter().zip(after.iter()).enumerate() {
        if index + 1 != line {
            assert_eq!(*old, *new, "line {}", index + 1);
        }
    }
    assert_eq!(
        draft.text().lines().nth(line - 1),
        Some("字号 = 17"),
        "edited line was {}: {}",
        line,
        draft.text()
    );
    assert_eq!(draft.validate().unwrap().font_size, 17.0);
    assert!(draft.is_dirty());
}

#[test]
fn choosing_and_clearing_an_option_only_edits_its_now_literal() {
    let mut draft = Draft::new(source());
    let line = line_of(&draft.document(), FieldId::Theme);
    assert!(!draft.set_now(line, Some("not offered")));
    assert!(!draft.is_dirty());
    let option = draft
        .document()
        .sections
        .iter()
        .flat_map(|section| &section.items)
        .find_map(|item| match item {
            Item::Setting(setting) if setting.line == line => match &setting.value {
                SettingValue::Choice(options) => options.get(2).cloned(),
                _ => None,
            },
            _ => None,
        })
        .unwrap();
    assert!(draft.set_now(line, Some(&option)));
    assert_eq!(
        draft.document().sections.iter().flat_map(|s| &s.items).find_map(|item| match item {
            Item::Setting(setting) if setting.line == line => setting.now.as_deref(),
            _ => None,
        }),
        Some(option.as_str())
    );
    assert!(draft.validate().is_ok());
    assert!(draft.set_now(line, None));
    assert!(draft.validate().is_ok());
    assert!(draft.document().source().contains(".now = none"));
}

#[test]
fn a_choice_without_now_gets_the_property_on_the_next_line() {
    let text = "# silens settings v2\n\n[Window]\ntheme = [\"system\", \"light\", \"dark\"]\nwrap = true\n";
    let mut draft = Draft::new(text.to_owned());
    assert!(draft.set_now(4, Some("dark")));
    assert!(draft.text().contains(
        "theme = [\"system\", \"light\", \"dark\"]\ntheme.now = \"dark\"\nwrap = true\n"
    ));
    let document = draft.document();
    assert!(document.errors.is_empty());
    assert!(matches!(document.sections[0].items[0], Item::Setting(_)));
    let Item::Setting(setting) = &document.sections[0].items[0] else { unreachable!() };
    assert!(matches!(setting.value, SettingValue::Choice(_)));
    assert_eq!(setting.now.as_deref(), Some("dark"));
}

#[test]
fn a_failed_save_keeps_the_file_and_the_saved_snapshot() {
    let path = std::env::temp_dir().join(format!("silens-draft-{}.conf", std::process::id()));
    let _ = std::fs::remove_file(&path);
    std::fs::write(&path, source()).unwrap();
    let mut draft = Draft::new(source());
    let line = line_of(&draft.document(), FieldId::FontSize);
    assert!(draft.set_literal(line, "999"));
    assert!(draft.validate().is_err());
    assert!(draft.save(&path).is_err());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), source());
    assert!(draft.is_dirty());
    assert!(draft.set_literal(line, "17"));
    let saved = draft.save(&path).unwrap();
    assert_eq!(saved.font_size, 17.0);
    assert!(!draft.is_dirty());
    assert!(std::fs::read_to_string(&path).unwrap().contains("= 17\n"));
    assert!(draft.document().errors.is_empty());
    let _ = std::fs::remove_file(&path);
}
