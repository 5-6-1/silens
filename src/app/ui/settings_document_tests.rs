//! The generic form is drawn from the document nodes, with no declared-field table involved.

use crate::configure::conf::{Item, SettingValue};
use crate::settings::Settings;
use crate::settings::settings::draft::Draft;

fn labels(ctx: &egui::Context, draft: &mut Draft) -> Vec<String> {
    let mut seen = Vec::new();
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        egui::ScrollArea::vertical().show(ui, |ui| {
            super::show(ui, draft);
        });
    });
    for clipped in &output.shapes {
        gather(&clipped.shape, &mut seen);
    }
    output.textures_delta.clear();
    seen
}

fn gather(shape: &egui::epaint::Shape, out: &mut Vec<String>) {
    match shape {
        egui::epaint::Shape::Text(text) => out.push(text.galley.text().to_owned()),
        egui::epaint::Shape::Vec(shapes) => {
            for shape in shapes {
                gather(shape, out);
            }
        }
        _ => {}
    }
}

#[test]
fn every_section_key_and_note_is_shown_as_written() {
    for lang in [crate::i18n::Locale::ZhHans, crate::i18n::Locale::En] {
        let text = Settings::default_for(lang).render();
        let document = crate::configure::conf::ConfigDocument::parse(&text);
        let mut draft = Draft::new(text);
        let ctx = egui::Context::default();
        let shown = labels(&ctx, &mut draft);
        for section in &document.sections {
            assert!(shown.iter().any(|label| label == &section.title), "{}", section.title);
            for item in &section.items {
                match item {
                    Item::Note { text, .. } => {
                        for word in super::super::settings_note::segments(text) {
                            assert!(shown.iter().any(|label| label == &word.text), "{}", word.text);
                        }
                    }
                    Item::Setting(setting) => {
                        assert!(shown.iter().any(|label| label == &setting.key), "{}", setting.key);
                    }
                    Item::Comment { text, .. } => {
                        assert!(shown.iter().any(|label| label == text), "{text}");
                    }
                }
            }
        }
    }
}

#[test]
fn handwritten_comments_are_shown_verbatim_including_inline_notes() {
    let text = "# deployment checklist\n[Release]\n## Roll back safely\n# keep *stars* literal\ndry_run = true # not live yet\nretries = 3\n";
    let mut draft = Draft::new(text.to_owned());
    let shown = labels(&egui::Context::default(), &mut draft);
    for expected in
        ["# deployment checklist", "# keep *stars* literal", "# not live yet", "Roll back safely"]
    {
        assert!(shown.iter().any(|label| label == expected), "{expected}: {shown:?}");
    }
    assert!(draft.validate().is_ok(), "comments do not change the document's settings");
    assert_eq!(draft.text(), text, "rendering a document never rewrites comments");
}

#[test]
fn a_number_shows_its_unit_and_edits_only_the_draft() {
    let text = Settings::default_for(crate::i18n::Locale::ZhHans).render();
    let document = crate::configure::conf::ConfigDocument::parse(&text);
    let size = document
        .sections
        .iter()
        .flat_map(|section| &section.items)
        .find_map(|item| match item {
            Item::Setting(setting) => match &setting.value {
                SettingValue::Number(value)
                    if setting.unit.as_deref() == Some("px") && *value == 13.0 =>
                {
                    Some(setting.clone())
                }
                _ => None,
            },
            _ => None,
        })
        .expect("the font size line");
    let mut draft = Draft::new(text);
    assert!(draft.set_literal(size.line, "18"));
    let shown = labels(&egui::Context::default(), &mut draft);
    assert!(shown.iter().any(|label| label == "px"), "{shown:?}");
    assert!(shown.iter().any(|label| label == "18"), "{shown:?}");
    assert!(shown.iter().any(|label| label == &size.key), "{shown:?}");
    let original = Settings::default_for(crate::i18n::Locale::ZhHans);
    assert_eq!(original.font_size, 13.0, "showing a draft must not change live settings");
}

#[test]
fn a_bad_literal_stays_in_the_document_and_is_diagnosed() {
    let text = Settings::default_for(crate::i18n::Locale::En).render();
    let document = crate::configure::conf::ConfigDocument::parse(&text);
    let size = document
        .sections
        .iter()
        .flat_map(|section| &section.items)
        .find_map(|item| match item {
            Item::Setting(setting) if matches!(setting.value, SettingValue::Number(_)) => {
                Some(setting.line)
            }
            _ => None,
        })
        .expect("a number");
    let mut draft = Draft::new(text);
    assert!(draft.set_literal(size, "999"));
    let shown = labels(&egui::Context::default(), &mut draft);
    assert!(draft.text().contains("字号 = 999"), "{}", draft.text());
    assert!(shown.iter().any(|label| label.contains("字号")), "{shown:?}");
    assert!(draft.validate().is_err());
}
