//! A built-in field's value in the plain text the command channel uses.

use super::{ChoiceSet, Field, FieldId, FieldKind, Settings, Value};

/// A built-in field's value in the plain text the command channel uses.
pub(crate) fn get_text(field: &Field, settings: &Settings) -> Option<String> {
    let value = match super::read(field, settings) {
        Value::Bool(value) => value.to_string(),
        Value::Number(value) => match field.id {
            FieldId::FontSize | FieldId::SidebarWidth => (value as f32).to_string(),
            _ => (value as i64).to_string(),
        },
        Value::Text(value) => {
            if matches!(field.id, FieldId::ThemeName | FieldId::FontFile) && value.is_empty() {
                return None;
            }
            value
        }
    };
    Some(value)
}

/// Set a built-in field from command text, keeping the refusals callers already depend on.
pub(crate) fn set_text(field: &Field, settings: &mut Settings, text: &str) -> Result<(), ()> {
    let value = text.trim();
    let value = match field.kind {
        FieldKind::Switch => {
            let on = if matches!(field.id, FieldId::Wrap | FieldId::SidebarOpen) {
                value == "true"
            } else {
                value != "false"
            };
            Value::Bool(on)
        }
        FieldKind::Number { min, max, .. } => {
            let number = match field.id {
                FieldId::FontSize => value
                    .parse::<f32>()
                    .ok()
                    .filter(|size| (6.0..=96.0).contains(size))
                    .map(f64::from),
                FieldId::Font => value.parse::<u8>().ok().filter(|code| *code <= 3).map(f64::from),
                FieldId::TabWidth => {
                    value.parse::<u8>().ok().map(|width| f64::from(width.clamp(1, 16)))
                }
                FieldId::Brightness => value
                    .parse::<i32>()
                    .ok()
                    .filter(|offset| (-20..=20).contains(offset))
                    .map(f64::from),
                FieldId::SidebarWidth => value.parse::<f32>().ok().map(f64::from),
                _ => value.parse::<f64>().ok(),
            }
            .ok_or(())?;
            Value::Number(number.clamp(min, max))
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
