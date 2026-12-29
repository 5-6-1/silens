//! Draw a settings draft from the nodes the file itself parses into.
//!
//! Nothing here knows a setting's identity. A bare boolean is a switch, a number a stepper,
//! a list a chooser, a quoted string a text input and a chord a shortcut input. The key text
//! is the label; notes are drawn where they stand; `.hint` is attached to the row's hover.

use crate::configure::conf::{self, Item, Setting, SettingValue};
use crate::settings::settings::draft::Draft;
use crate::{i18n, theme};

use super::settings_controls::settings_number::{NumberRow, document_control as number};
use super::settings_controls::settings_text::{self, document_control as text_input};
use super::settings_controls::{PageControls, dropdown};
use super::settings_shortcut::{self, Recorder};

/// Draw every section, note and setting of `draft`. Returns true when a control changed it.
#[cfg(test)]
pub(crate) fn show(ui: &mut egui::Ui, draft: &mut Draft) -> bool {
    show_marked(ui, draft, None, &mut Recorder::default(), &mut PageControls::default(), &mut None)
        .0
}

/// Draw the document and report where each section heading landed. A pending directory jump
/// brings that section to the top of the scroll viewport.
pub(crate) fn show_marked(
    ui: &mut egui::Ui, draft: &mut Draft, jump: Option<usize>, shortcut: &mut Recorder,
    controls: &mut PageControls, pending: &mut Option<std::path::PathBuf>,
) -> (bool, Vec<(usize, egui::Rect)>) {
    let document = draft.document();
    for error in &document.errors {
        ui.colored_label(ui.visuals().error_fg_color, format!("{}: {}", error.line, error.message));
    }
    if !document.errors.is_empty() {
        ui.add_space(6.0);
    }
    let mut changed = false;
    let mut marks = Vec::new();
    for item in &document.leading {
        match item {
            Item::Note { text, .. } => super::settings_note::show(ui, text, pending),
            Item::Comment { text, .. } => comment(ui, text),
            Item::Setting(_) => {}
        }
        ui.add_space(4.0);
    }
    for (index, section) in document.sections.iter().enumerate() {
        ui.add_space(if index == 0 { 7.0 } else { 22.0 });
        let heading = ui.label(
            egui::RichText::new(&section.title).size(23.0).strong().color(theme::active().text),
        );
        if jump == Some(index) {
            ui.scroll_to_rect_animation(
                heading.rect,
                Some(egui::Align::TOP),
                egui::style::ScrollAnimation::none(),
            );
        }
        marks.push((index, heading.rect));
        ui.add_space(6.0);
        for item in &section.items {
            match item {
                Item::Note { text: note, .. } => {
                    ui.add_space(2.0);
                    super::settings_note::show(ui, note, pending);
                    ui.add_space(6.0);
                }
                Item::Comment { text, .. } => {
                    comment(ui, text);
                    ui.add_space(4.0);
                }
                Item::Setting(setting) => {
                    changed |= setting_row(ui, draft, setting, shortcut, controls);
                    ui.add_space(5.0);
                }
            }
        }
    }
    ui.add_space(18.0);
    (changed, marks)
}

/// A plain handwritten comment is shown as it was written, without Markdown styling.
fn comment(ui: &mut egui::Ui, text: &str) {
    ui.label(egui::RichText::new(text).monospace().size(12.5).color(theme::active().text2));
}

/// One setting is one Windows-style settings card on the page's tinted paper.
fn card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let palette = theme::active();
    egui::Frame::new()
        .fill(palette.card)
        .stroke(egui::Stroke::new(1.0, palette.border_soft))
        .corner_radius(theme::radius_md())
        .inner_margin(egui::Margin::symmetric(18, 12))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            add(ui)
        })
        .inner
}

fn setting_row(
    ui: &mut egui::Ui, draft: &mut Draft, setting: &Setting, shortcut: &mut Recorder,
    controls: &mut PageControls,
) -> bool {
    let mut changed = false;
    let key = setting.key.as_str();
    let line = setting.line;
    let picture = ui.scope(|ui| {
        card(ui, |ui| match &setting.value {
            SettingValue::Bool(value) => {
                let mut on = *value;
                ui.horizontal(|ui| {
                    ui.add(
                        egui::Label::new(egui::RichText::new(key).color(theme::active().text))
                            .truncate(),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if super::settings_controls::switch(ui, &mut on).changed() {
                            changed = draft.set_literal(line, if on { "true" } else { "false" });
                        }
                        let state = if on { "settings-switch-on" } else { "settings-switch-off" };
                        ui.label(egui::RichText::new(i18n::t(state)).color(theme::active().text));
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
                if number(
                    ui,
                    &mut controls.numbers,
                    line,
                    &mut number_value,
                    NumberRow { label: key, bounds, unit: setting.unit.as_deref(), focus: false },
                ) {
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
                    ui.add(egui::Label::new(key).truncate());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        chosen = dropdown(
                            ui,
                            &mut controls.dropdown,
                            owner,
                            &current,
                            options,
                            selected,
                            false,
                        );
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
                    &mut controls.texts,
                    &mut edited,
                    settings_text::DocumentRow {
                        line,
                        label: key,
                        show: setting.show.as_deref(),
                        pick: setting.pick,
                        filter: setting.filter.as_deref(),
                    },
                ) {
                    changed = draft.set_literal(line, &conf::quote(&edited));
                }
            }
            SettingValue::Keys(chords) => {
                let mut edited = chords.join(", ");
                let font = egui::TextStyle::Monospace.resolve(ui.style());
                let measured = ui
                    .painter()
                    .layout_no_wrap(edited.clone(), font, egui::Color32::PLACEHOLDER)
                    .size()
                    .x;
                let width = (measured + 24.0).clamp(96.0, 240.0);
                let (edited_changed, controls_changed) = settings_text::document_control_with(
                    ui,
                    &mut controls.texts,
                    line,
                    key,
                    &mut edited,
                    width,
                    |ui| settings_shortcut::controls(ui, draft, setting, shortcut),
                );
                if edited_changed {
                    changed = draft.set_literal(line, edited.trim());
                }
                changed |= controls_changed;
            }
        })
    });
    if let Some(hint) = setting.hint() {
        picture.response.on_hover_text(hint);
    }
    changed
}

#[cfg(test)]
#[path = "settings_document_tests.rs"]
mod tests;
