//! Writing built-in fields and their editor hints back into `settings.conf`.

use super::{Field, FieldId, FieldKind, Settings, Value, options};
use crate::configure::conf::{self, Pick};

fn choice(out: &mut String, key: &str, fixed: Vec<String>, current: &str) {
    let mut options = fixed;
    if !options.iter().any(|option| option == current) {
        options.push(current.to_owned());
    }
    let list: Vec<String> = options.iter().map(|option| conf::quote(option)).collect();
    out.push_str(&format!("{key} = [{}]\n{key}.now = {}\n", list.join(", "), conf::quote(current)));
}

/// Append one field's line, or nothing when it holds an omitted default.
pub(crate) fn write_line(field: &Field, settings: &Settings, out: &mut String) {
    let value = super::read(field, settings);
    if !field.always {
        let default = super::read(field, &Settings::default());
        let untouched = matches!((&value, &default), (Value::Bool(a), Value::Bool(b)) if a == b)
            || matches!((&value, &default), (Value::Number(a), Value::Number(b)) if a == b)
            || matches!((&value, &default), (Value::Text(a), Value::Text(b)) if a == b);
        if untouched {
            return;
        }
    }
    let key = field.key;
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
        (FieldKind::Choice(set), Value::Text(current)) => {
            choice(out, key, options(*set), &current);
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
    if let Some(unit) = field.unit() {
        out.push_str(&format!("{}.unit = {}\n", field.key, conf::quote(unit)));
    }
    if let Some(key) = field.placeholder_key() {
        out.push_str(&format!("{}.show = {}\n", field.key, conf::quote(&crate::i18n::t(key))));
    }
    if let Some(pick) = field.pick() {
        let kind = match pick {
            Pick::File => "file",
            Pick::Folder => "folder",
        };
        out.push_str(&format!("{}.pick = {kind}\n", field.key));
    }
    if let Some(key) = field.filter_key() {
        let filter = crate::i18n::t(key);
        out.push_str(&format!("{}.filter = {}\n", field.key, conf::quote(&filter)));
    }
}
