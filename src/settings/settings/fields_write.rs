//! Writing built-in fields and their editor hints back into `settings.conf`.

use super::{Field, FieldId, FieldKind, Settings, Value};
use crate::configure::conf::{self, Pick};
use crate::settings::settings::words;

fn choice(field: &Field, out: &mut String, key: &str, current: &str) {
    let codes = words::codes(field);
    let labels = words::options(field, crate::i18n::current());
    let word = codes
        .iter()
        .position(|code| code == current)
        .and_then(|index| labels.get(index).cloned())
        .unwrap_or_else(|| current.to_owned());
    let mut options = labels;
    if !options.contains(&word) {
        options.push(word.clone());
    }
    let list: Vec<String> = options.iter().map(|option| conf::option_literal(option)).collect();
    out.push_str(&format!(
        "{key} = [{}]\n{key}.now = {}\n",
        list.join(", "),
        conf::option_literal(&word)
    ));
}

/// Append one field's line, or nothing when it holds an omitted default.
pub(crate) fn write_line(field: &Field, settings: &Settings, out: &mut String) {
    let value = super::read(field, settings);
    if field.id == FieldId::ThemeName && settings.theme_name.is_none() {
        return;
    }
    if !field.always {
        let default = super::read(field, &Settings::default());
        let untouched = matches!((&value, &default), (Value::Bool(a), Value::Bool(b)) if a == b)
            || matches!((&value, &default), (Value::Number(a), Value::Number(b)) if a == b)
            || matches!((&value, &default), (Value::Text(a), Value::Text(b)) if a == b);
        if untouched {
            return;
        }
    }
    let key = &words::label(field, crate::i18n::current());
    match (&field.kind, value) {
        (FieldKind::Switch, Value::Bool(value)) => {
            out.push_str(&format!("{key} = {value}\n"));
        }
        (FieldKind::Number { .. }, Value::Number(value)) => match field.id {
            FieldId::FontSize | FieldId::SidebarWidth => {
                out.push_str(&format!("{key} = {}\n", conf::number_literal(value)));
            }
            _ => out.push_str(&format!("{key} = {}\n", value as i64)),
        },
        (FieldKind::Choice(_), Value::Text(current)) => {
            choice(field, out, key, &current);
        }
        (FieldKind::Text, Value::Text(value)) => {
            out.push_str(&format!("{key} = {}\n", conf::quote(&value)));
        }
        _ => {}
    }
}

/// Append the hints that belong to a field just written: placeholder, picker, folder/file choice.
/// They are properties of the same key, not settings of their own, and never change its value.
pub(crate) fn write_hints(field: &Field, out: &mut String) {
    let key = &words::label(field, crate::i18n::current());
    if let FieldKind::Number { min, max, step } = field.kind {
        for (suffix, value) in [("min", min), ("max", max), ("step", step)] {
            out.push_str(&format!("{key}.{suffix} = {}\n", conf::number_literal(value)));
        }
    }
    if let Some(unit) = field.unit() {
        out.push_str(&format!("{}.unit = {}\n", key, conf::quote(unit)));
    }
    if let Some(hint) = field.placeholder_key() {
        out.push_str(&format!("{}.show = {}\n", key, conf::quote(&crate::i18n::t(hint))));
    }
    if let Some(pick) = field.pick() {
        let kind = match pick {
            Pick::File => "file",
            Pick::Folder => "folder",
        };
        out.push_str(&format!("{}.pick = {kind}\n", key));
    }
    if let Some(filter_key) = field.filter_key() {
        let filter = crate::i18n::t(filter_key);
        out.push_str(&format!("{}.filter = {}\n", key, conf::quote(&filter)));
    }
}
