//! Draw a settings draft from the nodes the file itself parses into.
//!
//! Nothing here knows a setting's identity. A bare boolean is a switch, a number a stepper,
//! a list a chooser, a quoted string a text input and a chord a shortcut input. The key text
//! is the label; notes are drawn where they stand; `.hint` is attached to the row's hover.

use crate::configure::conf::{self, Item, Setting, SettingValue};
use crate::settings::settings::draft::Draft;

use super::settings_controls::dropdown;
use super::settings_controls::settings_number::document_control as number;
use super::settings_controls::settings_text::document_control as text_input;

/// Draw every section, note and setting of `draft`. Returns true when a control changed it.
pub(crate) fn show(ui: &mut egui::Ui, draft: &mut Draft) -> bool {
    let document = draft.document();
    for error in &document.errors {
        ui.colored_label(ui.visuals().error_fg_color, format!("{}: {}", error.line, error.message));
    }
    if !document.errors.is_empty() {
        ui.add_space(6.0);
    }
    let mut changed = false;
    for section in &document.sections {
        ui.add_space(8.0);
        ui.heading(&section.title);
        for item in &section.items {
            match item {
                Item::Note { text: note, .. } => {
                    ui.add_space(4.0);
                    super::settings_note::show(ui, note);
                    ui.add_space(4.0);
                }
                Item::Setting(setting) => {
                    changed |= setting_row(ui, draft, setting);
                }
            }
        }
    }
    changed
}

fn setting_row(ui: &mut egui::Ui, draft: &mut Draft, setting: &Setting) -> bool {
    let mut changed = false;
    let key = setting.key.as_str();
    let line = setting.line;
    let picture = ui.scope(|ui| match &setting.value {
        SettingValue::Bool(value) => {
            let mut on = *value;
            ui.horizontal(|ui| {
                ui.label(key);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.checkbox(&mut on, "").changed() {
                        changed = draft.set_literal(line, if on { "true" } else { "false" });
                    }
                });
            });
        }
        SettingValue::Number(value) => {
            let mut number_value = *value;
            let bounds = (
                setting.min.unwrap_or(-1.0e12),
                setting.max.unwrap_or(1.0e12),
                setting.step.unwrap_or(1.0),
            );
            if number(ui, line, key, &mut number_value, bounds, setting.unit.as_deref(), false) {
                changed = draft.set_literal(line, &conf::number_literal(number_value));
            }
        }
        SettingValue::Choice(options) => {
            let current = setting.now.clone().unwrap_or_default();
            let selected =
                setting.now.as_ref().and_then(|now| options.iter().position(|o| o == now));
            let owner = egui::Id::unique(("settings-document-choice", line, key));
            let mut chosen = None;
            ui.horizontal(|ui| {
                ui.label(key);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    chosen = dropdown(ui, owner, &current, options, selected, false);
                });
            });
            if let Some(index) = chosen
                && let Some(option) = options.get(index)
            {
                changed = draft.set_now(line, Some(option));
            }
        }
        SettingValue::Text(value) => {
            let mut edited = value.clone();
            if text_input(
                ui,
                line,
                key,
                &mut edited,
                setting.show.as_deref(),
                setting.pick,
                setting.filter.as_deref(),
            ) {
                changed = draft.set_literal(line, &conf::quote(&edited));
            }
        }
        SettingValue::Keys(chords) => {
            let mut edited = chords.join(", ");
            if text_input(ui, line, key, &mut edited, None, None, None) {
                changed = draft.set_literal(line, edited.trim());
            }
        }
    });
    if let Some(hint) = setting.hint() {
        picture.response.on_hover_text(hint);
    }
    changed
}

#[cfg(test)]
#[path = "settings_document_tests.rs"]
mod tests;
