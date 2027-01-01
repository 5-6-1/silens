//! Shortcut rows in `settings.conf`.
//!
//! The actions keep their stable English ids inside the app; the file uses the same words the
//! menus show. The list written for an action is its complete key set; `none` means no keys.

use super::Settings;
use crate::app::ui::keymap::{self, Binding};
use crate::configure::conf::{ConfigDocument, Item, Setting, SettingValue};

pub(super) fn named(key: &str) -> Option<&'static Binding> {
    keymap::named_by(key)
}

/// A line written for one of the shortcut actions, or `None` for every other setting.
pub(super) fn diagnose(key: &str, setting: &Setting) -> Option<String> {
    let binding = named(key)?;
    if !matches!(setting.value, SettingValue::Keys(_)) {
        if super::super::words::find(key).is_some() {
            return None;
        }
        return Some(format!("`{key}` expects key combinations such as ctrl+shift+s"));
    }
    let _ = binding;
    None
}

/// Apply a key list to `out`. Returns false if the row is a known action with an unusable value.
pub(super) fn apply(setting: &Setting, out: &mut Settings) -> bool {
    let SettingValue::Keys(chords) = &setting.value else {
        return false;
    };
    let Some(binding) = named(&setting.key) else {
        return false;
    };
    if let Some(replacement) = keymap::override_chords(binding, chords) {
        out.keys.insert(binding.name.to_owned(), replacement);
    } else {
        out.keys.remove(binding.name);
    }
    true
}

/// A chord belongs to one row. Defaults and hand-written Keys rows share the same namespace,
/// so a duplicate is reported against the later row and stops `Draft::validate` from saving.
pub(super) fn conflicts(document: &ConfigDocument) -> Vec<super::Problem> {
    let mut seen: Vec<(usize, &str, &str)> = Vec::new();
    let mut problems = Vec::new();
    for item in document.sections.iter().flat_map(|section| &section.items) {
        let Item::Setting(setting) = item else { continue };
        let SettingValue::Keys(chords) = &setting.value else { continue };
        for chord in chords {
            if let Some((line, key, _)) =
                seen.iter().find(|(_, _, known)| keymap::same_chord(known, chord))
            {
                problems.push(super::Problem {
                    line: setting.line,
                    key: Some(setting.key.clone()),
                    message: format!(
                        "`{}` uses `{chord}`, already bound to `{key}` on line {line}",
                        setting.key
                    ),
                });
            } else {
                seen.push((setting.line, &setting.key, chord));
            }
        }
    }
    problems
}

/// The keyboard section: one natural-language row per action, including currently unbound ones.
pub(super) fn write(out: &mut String, settings: &Settings) {
    for binding in keymap::BINDABLE {
        let written = settings.keys.get(binding.name).map(String::as_str);
        let chords = keymap::effective_chords(binding, written);
        out.push_str(&format!(
            "{} = {}\n",
            crate::i18n::t(binding.label),
            keymap::chord_literal(&chords)
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shortcut_follows_the_interface_language() {
        let translated = crate::i18n::with_locale(crate::i18n::Locale::ZhHans, || {
            named("保存").map(|binding| binding.name)
        });
        assert_eq!(translated, Some("save"));
        assert_eq!(named("key.save").map(|binding| binding.name), Some("save"));
        // `wrap` is both a field id and an action id; its value decides which one is meant.
        assert_eq!(named("wrap").map(|binding| binding.name), Some("wrap"));
    }

    #[test]
    fn a_written_list_replaces_the_defaults_and_none_unbinds() {
        let binding = named("save").unwrap();
        let chords = vec!["ctrl+s".to_owned(), "ctrl+shift+s".to_owned()];
        assert_eq!(
            keymap::override_chords(binding, &chords).as_deref(),
            Some("ctrl+s, ctrl+shift+s")
        );
        assert_eq!(
            keymap::effective_chords(binding, Some("ctrl+shift+s")),
            vec!["ctrl+shift+s".to_owned()]
        );
        assert!(keymap::override_chords(binding, &[]).is_some());
        assert_eq!(keymap::effective_chords(binding, Some("none")), Vec::<String>::new());
    }

    #[test]
    fn the_file_lists_real_keys_in_the_current_language() {
        let text = crate::i18n::with_locale(crate::i18n::Locale::ZhHans, || {
            super::super::render(&Settings::default())
        });
        assert!(text.contains("[键盘]"), "{text}");
        assert!(text.contains("保存 = ctrl+s\n"), "{text}");
        assert!(text.contains("重做 = ctrl+shift+z, ctrl+y\n"), "{text}");
        assert!(text.contains("跳行 = ctrl+g, ctrl+l, f4\n"), "{text}");
        let keyboard = text.split("[键盘]").nth(1).expect("the keyboard section");
        let keyboard = keyboard.split("\n[").next().unwrap();
        assert!(!keyboard.contains("内置"), "{keyboard}");
        assert!(!keyboard.contains("key.save"), "{keyboard}");
    }

    #[test]
    fn replacements_survive_a_round_trip_and_legacy_keys_still_load() {
        let english = |settings: &Settings| {
            crate::i18n::with_locale(crate::i18n::Locale::En, || super::super::render(settings))
        };
        let text = english(&Settings::default()).replace("Save = ctrl+s", "Save = ctrl+shift+s");
        let saved = super::super::parse(&text).expect("the edited file is valid");
        assert_eq!(saved.keys.get("save").map(String::as_str), Some("ctrl+shift+s"));
        let shown = english(&saved);
        assert!(shown.contains("Save = ctrl+shift+s\n"), "{shown}");
        assert!(!shown.contains("Save = ctrl+s\n"), "{shown}");
        assert_eq!(super::super::parse(&shown).unwrap().keys, saved.keys);

        let cleared = english(&Settings::default()).replace("Save = ctrl+s", "Save = none");
        let saved = super::super::parse(&cleared).expect("none is valid");
        assert_eq!(saved.keys.get("save").map(String::as_str), Some("none"));
        assert!(english(&saved).contains("Save = none\n"));

        let legacy =
            "# silens settings v2\n\n[键盘]\nkey.save = ctrl-shift-q\nkey.goto = ctrl+g, f6\n";
        let saved = super::super::parse(legacy).expect("legacy key.* entries load");
        assert_eq!(saved.keys.get("save").map(String::as_str), Some("ctrl+shift+q"));
        assert_eq!(saved.keys.get("goto").map(String::as_str), Some("ctrl+g, f6"));
        assert!(english(&saved).contains("Save = ctrl+shift+q\n"));
    }

    #[test]
    fn every_locale_writes_rows_that_read_back_as_defaults() {
        for locale in
            std::iter::once(crate::i18n::Locale::En).chain(crate::i18n::ALL.iter().copied())
        {
            let text =
                crate::i18n::with_locale(locale, || super::super::render(&Settings::default()));
            let parsed = super::super::parse(&text).expect("the default rows parse");
            assert!(parsed.keys.is_empty(), "default rows must not become extras: {text}");
            assert!(!text.contains("key.save"), "{text}");
        }
    }
}
