//! The controls a declared built-in field takes, picked from its value shape.

use crate::settings::settings::fields::{self, Field, FieldId, FieldKind, Value};
use crate::*;

pub(super) fn theme_label(code: &str) -> String {
    match code {
        "light" => i18n::t("view-theme-light"),
        "dark" => i18n::t("view-theme-dark"),
        _ => i18n::t("view-theme-system"),
    }
}

/// Draw one declared field at its current value and report whether the reader changed it.
pub(super) fn field_control(
    ui: &mut egui::Ui, field: &Field, label: &str, value: &mut Value, focus: bool,
) -> bool {
    match (&field.kind, value) {
        (FieldKind::Switch, Value::Bool(on)) => {
            let response = ui.checkbox(on, label);
            if focus {
                response.request_focus();
            }
            response.changed()
        }
        (FieldKind::Number { min, max, step }, Value::Number(number)) => {
            ui.label(label);
            let response = ui.add(egui::Slider::new(number, *min..=*max).step_by(*step));
            if focus {
                response.request_focus();
            }
            response.changed()
        }
        (FieldKind::Choice(set), Value::Text(choice)) => {
            ui.label(label);
            let before = choice.clone();
            let selected = choice_label(field, choice);
            let response = egui::ComboBox::from_id_salt(("settings-field", field.key))
                .selected_text(selected)
                .show_ui(ui, |ui| {
                    for option in fields::options(*set) {
                        let text = choice_label(field, &option);
                        if ui.selectable_label(*choice == option, text).clicked() {
                            *choice = option;
                        }
                    }
                })
                .response;
            if focus {
                response.request_focus();
            }
            *choice != before
        }
        (FieldKind::Text, Value::Text(text)) => {
            ui.label(label);
            let response = ui.add(egui::TextEdit::singleline(text).desired_width(280.0));
            if focus {
                response.request_focus();
            }
            response.changed()
        }
        _ => false,
    }
}

fn choice_label(field: &Field, code: &str) -> String {
    match (field.id, code) {
        (FieldId::Theme, code) => theme_label(code),
        (FieldId::Lang, "auto") => i18n::t("view-language-auto"),
        (FieldId::Lang, code) => i18n::Locale::from_code(code)
            .map(|locale| locale.name().to_owned())
            .unwrap_or_else(|| code.to_owned()),
        _ => code.to_owned(),
    }
}
