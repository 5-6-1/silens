//! The stable identities behind the words a settings file shows a reader.
//!
//! A file is written in its reader's language, so the page must never translate its text
//! again. These small lookups let the writer spell a field or an option and let the reader
//! find the same built-in setting again in any shipped language. The identity of a field is
//! [`super::fields::FieldId`]; its spelling is only presentation.

use super::Settings;
use super::fields::{self, ChoiceSet, Field, FieldId, FieldKind, Value};
use crate::configure::conf::Setting;
use crate::i18n::{self, Locale};

fn locales() -> impl Iterator<Item = Locale> {
    std::iter::once(Locale::En).chain(i18n::ALL.iter().copied())
}

/// The translated name of a built-in setting, read without changing the window's language.
pub(super) fn label(field: &Field, locale: Locale) -> String {
    i18n::with_locale(locale, || i18n::t(field.label_key()))
}

/// The built-in setting a name on disk means; legacy code names stay readable.
pub(crate) fn find(name: &str) -> Option<&'static Field> {
    fields::ALL
        .iter()
        .find(|field| field.key == name || locales().any(|locale| label(field, locale) == name))
}

fn option_label(field: &Field, code: &str, locale: Locale) -> String {
    match (field.id, code) {
        (FieldId::Theme, "system") => i18n::with_locale(locale, || i18n::t("view-theme-system")),
        (FieldId::Theme, "light") => i18n::with_locale(locale, || i18n::t("view-theme-light")),
        (FieldId::Theme, "dark") => i18n::with_locale(locale, || i18n::t("view-theme-dark")),
        (FieldId::Lang, "auto") => i18n::with_locale(locale, || i18n::t("view-language-auto")),
        (FieldId::Lang, code) => Locale::from_code(code)
            .map(|locale| locale.name().to_owned())
            .unwrap_or_else(|| code.to_owned()),
        _ => code.to_owned(),
    }
}

/// The option codes a new choice offers. An installed theme pack keeps its own name, and the
/// empty entry means "no pack" only for old files: new choices do not offer a blank option.
pub(super) fn codes(field: &Field) -> Vec<String> {
    let FieldKind::Choice(set) = field.kind else {
        return Vec::new();
    };
    fields::options(set)
        .into_iter()
        .filter(|code| !(set == ChoiceSet::ThemeName && code.is_empty()))
        .collect()
}

/// Option words in a reader's language, in the same order as [`codes`].
pub(super) fn options(field: &Field, locale: Locale) -> Vec<String> {
    codes(field).iter().map(|code| option_label(field, code, locale)).collect()
}

/// The code behind an option word, accepting the old English codes as well.
fn option_code(field: &Field, word: &str) -> Option<String> {
    let FieldKind::Choice(set) = field.kind else {
        return None;
    };
    if let Some(code) = fields::options(set).into_iter().find(|code| {
        code == word || locales().any(|locale| option_label(field, code, locale) == word)
    }) {
        return Some(code);
    }
    if set == ChoiceSet::ThemeName { Some(word.to_owned()) } else { None }
}

/// Turn one parsed document value into the typed value the rest of the app already uses.
pub(super) fn from_setting(field: &Field, setting: &Setting) -> Option<Value> {
    if !fields::accepts(field, setting) {
        return None;
    }
    Some(match (&field.kind, &setting.value) {
        (FieldKind::Switch, crate::configure::conf::SettingValue::Bool(value)) => {
            Value::Bool(*value)
        }
        (FieldKind::Number { .. }, crate::configure::conf::SettingValue::Number(value)) => {
            Value::Number(*value)
        }
        (FieldKind::Text, crate::configure::conf::SettingValue::Text(value)) => {
            Value::Text(value.clone())
        }
        (FieldKind::Choice(_), crate::configure::conf::SettingValue::Text(value)) => {
            Value::Text(option_code(field, value)?)
        }
        (FieldKind::Choice(set), crate::configure::conf::SettingValue::Choice(options)) => {
            let Some(word) = setting.now.clone().or_else(|| options.first().cloned()) else {
                return Some(Value::Text(if *set == ChoiceSet::ThemeName {
                    String::new()
                } else {
                    fields::options(*set).first().cloned().unwrap_or_default()
                }));
            };
            Value::Text(option_code(field, &word)?)
        }
        _ => return None,
    })
}

/// Read one built-in field from a document and apply the same normalisation as before.
pub(super) fn apply(field: &Field, setting: &Setting, settings: &mut Settings) -> bool {
    from_setting(field, setting).is_some_and(|value| fields::write(field, settings, value))
}

#[cfg(test)]
#[path = "words_tests.rs"]
mod words_tests;
