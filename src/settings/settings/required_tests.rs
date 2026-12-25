use super::super::super::fields::{self, FieldId};
use super::*;
use crate::i18n::Locale;
use crate::settings::Settings;

fn rendered() -> String {
    crate::i18n::with_locale(Locale::En, || Settings::default_for(Locale::En).render_settings())
}

fn label(id: FieldId) -> String {
    let field = fields::ALL.iter().find(|field| field.id == id).unwrap();
    words::label(field, Locale::En)
}

fn without(mut text: String, id: FieldId) -> String {
    let name = label(id);
    text = text
        .lines()
        .filter(|line| {
            !line.starts_with(&format!("{name} =")) && !line.starts_with(&format!("{name}."))
        })
        .collect::<Vec<_>>()
        .join("\n");
    text.push('\n');
    text
}

#[test]
fn missing_required_settings_are_reported_without_a_fake_line_number() {
    crate::i18n::with_locale(Locale::En, || {
        let good = rendered();
        assert!(parse_checked(&good).is_some(), "the generated document is complete");
        let broken = [FieldId::AutoLoadLarge, FieldId::TabWidth, FieldId::IndentTabs]
            .into_iter()
            .fold(good, without);
        let problems = super::super::diagnose(&broken);
        let keys: Vec<_> = problems.iter().filter_map(|problem| problem.key.as_deref()).collect();
        assert_eq!(keys, ["auto_load_large", "tab_width", "indent_tabs"]);
        assert!(problems.iter().all(|problem| problem.line == 0));
        assert!(problems.iter().any(|problem| problem.message.contains("Tab width")));
        assert!(parse_checked(&broken).is_none(), "strict loading must reject the gap");
        assert!(super::super::parse(&broken).is_some(), "the lenient document view still opens");
    });
}

#[test]
fn optional_rows_and_handwritten_configs_may_still_be_omitted() {
    crate::i18n::with_locale(Locale::En, || {
        let shorter = [FieldId::FontFile, FieldId::Tools]
            .into_iter()
            .fold(rendered(), without)
            .replace("Save = ctrl+s\n", "");
        assert!(super::super::diagnose(&shorter).is_empty());
        assert!(parse_checked(&shorter).is_some());
        let hand = "# Release plan\n[release]\ndryrun = true\nretries = 3\nmode = [safe, fast]\nmode.now = safe\n";
        assert!(super::super::diagnose(hand).is_empty());
        assert!(parse_checked(hand).is_some());
    });
}

#[test]
fn a_required_choice_without_its_current_value_is_rejected() {
    crate::i18n::with_locale(Locale::En, || {
        let name = label(FieldId::Renderer);
        let good = rendered();
        let broken = good.replace(&format!("{name}.now = auto\n"), &format!("{name}.now = none\n"));
        assert_ne!(broken, good, "the chosen value row must be the one the writer emitted");
        let problems = super::super::diagnose(&broken);
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert_eq!(problems[0].key.as_deref(), Some("renderer.now"), "{problems:?}\n{broken}");
        assert!(parse_checked(&broken).is_none());
    });
}
