//! A built-in field's value in the plain text the command channel uses.

use super::{ChoiceSet, Field, FieldKind, Settings, Value};

/// A built-in field's value in the plain text the command channel uses.
pub(crate) fn get_text(field: &Field, settings: &Settings) -> Option<String> {
    let value = match super::read(field, settings) {
        Value::Bool(value) => value.to_string(),
        Value::Number(value) if field.whole => (value as i64).to_string(),
        Value::Number(value) => (value as f32).to_string(),
        Value::Text(value) if value.is_empty() => return None,
        Value::Text(value) => value,
    };
    Some(value)
}

/// Set a built-in field from command text, keeping the refusals callers already depend on.
pub(crate) fn set_text(field: &Field, settings: &mut Settings, text: &str) -> Result<(), ()> {
    let value = text.trim();
    let value = match field.kind {
        FieldKind::Switch => Value::Bool(match value {
            "true" | "on" | "1" => true,
            "false" | "off" | "0" => false,
            _ => return Err(()),
        }),
        FieldKind::Number { min, max, .. } => {
            let number = value.parse::<f64>().ok().filter(|number| {
                min <= *number && *number <= max && (!field.whole || number.fract() == 0.0)
            });
            Value::Number(number.ok_or(())?)
        }
        FieldKind::Choice(set) => {
            let valid = match set {
                ChoiceSet::Theme | ChoiceSet::ThemeName => true,
                ChoiceSet::Language => {
                    value.is_empty() || value == "auto" || {
                        crate::i18n::Locale::from_code(value).is_some()
                    }
                }
                ChoiceSet::Renderer => matches!(value, "auto" | "glow" | "wgpu" | "software"),
            };
            if !valid {
                return Err(());
            }
            Value::Text(value.to_owned())
        }
        FieldKind::Text => Value::Text(value.to_owned()),
    };
    if super::write(field, settings, value) { Ok(()) } else { Err(()) }
}
