//! Number rows: − value + stepper, direct entry, and a refused value that never reaches settings.

use crate::configure::conf;
#[cfg(test)]
use crate::settings::settings::fields::Field;
use crate::*;

#[derive(Clone, Default)]
struct Editing {
    text: String,
    error: Option<String>,
    focused: bool,
}

/// The in-progress number drafts on one settings page, keyed by row control id.
#[derive(Default)]
pub(crate) struct Drafts(std::collections::HashMap<egui::Id, Editing>);

#[derive(Clone, Copy)]
struct RowState {
    id: egui::Id,
    whole: bool,
}

/// The appearance and limits of one number row.
#[derive(Clone, Copy)]
pub(crate) struct NumberRow<'a> {
    pub(crate) label: &'a str,
    pub(crate) bounds: (f64, f64, f64),
    pub(crate) unit: Option<&'a str>,
    pub(crate) focus: bool,
}

#[cfg(test)]
fn editing_id(field: &Field) -> egui::Id {
    egui::Id::unique(("settings-number", field.key))
}

/// Integral built-ins store integers; font size and sidebar width store fractions.
#[cfg(test)]
fn wants_whole(field: &Field) -> bool {
    field.whole
}

fn range_error(min: f64, max: f64, whole: bool) -> String {
    let key = if whole { "settings-number-whole" } else { "settings-number-range" };
    i18n::tf(
        key,
        &[
            ("min", i18n::Val::Str(conf::number_literal(min))),
            ("max", i18n::Val::Str(conf::number_literal(max))),
        ],
    )
}

fn parse(text: &str, min: f64, max: f64, whole: bool) -> Option<f64> {
    let value = text.trim().parse::<f64>().ok()?;
    if !value.is_finite() || value < min || value > max || (whole && value.fract() != 0.0) {
        return None;
    }
    Some(value)
}

fn step_target(current: f64, direction: i32, min: f64, max: f64, step: f64) -> Option<f64> {
    if !(step > 0.0 && step.is_finite()) {
        return None;
    }
    let next = (current + f64::from(direction) * step).clamp(min, max);
    ((next - current).abs() > f64::EPSILON).then_some(next)
}

/// Draw a bounded number row and report whether a committed value changed.
#[cfg(test)]
pub(super) fn number_control(
    ui: &mut egui::Ui, drafts: &mut Drafts, field: &Field, label: &str, value: &mut f64,
    bounds: (f64, f64, f64), focus: bool,
) -> bool {
    let row = RowState { id: editing_id(field), whole: wants_whole(field) };
    let look = NumberRow { label, bounds, unit: field.unit(), focus };
    number_row(ui, drafts, row, value, look)
}

/// Draw a configuration-owned numeric parameter with the same input, stepper and validation.
/// Parameters keep fractional values, so text entry is not restricted to whole numbers.
#[cfg(test)]
pub(crate) fn parameter_control(
    ui: &mut egui::Ui, drafts: &mut Drafts, index: usize, key: &'static str, value: &mut f64,
    look: NumberRow<'_>,
) -> bool {
    let row =
        RowState { id: egui::Id::unique(("settings-parameter-number", index, key)), whole: false };
    number_row(ui, drafts, row, value, look)
}

/// A numeric control driven by a parsed document node rather than a declared field.
pub(crate) fn document_control(
    ui: &mut egui::Ui, drafts: &mut Drafts, line: usize, value: &mut f64, look: NumberRow<'_>,
) -> bool {
    let row = RowState { id: egui::Id::unique(("settings-document-number", line)), whole: false };
    number_row(ui, drafts, row, value, look)
}

fn number_row(
    ui: &mut egui::Ui, drafts: &mut Drafts, row: RowState, value: &mut f64, look: NumberRow<'_>,
) -> bool {
    let RowState { id, whole } = row;
    let NumberRow { label, bounds, unit, focus } = look;
    let (min, max, step) = bounds;
    let mut edit = drafts.0.remove(&id).unwrap_or_default();
    let was_focused = edit.focused;
    if !was_focused {
        edit.text = conf::number_literal(*value);
    }
    let mut changed = false;
    let mut step_direction = 0;
    let mut text_focused = false;
    let mut reset_caret = false;

    let narrow = ui.available_width() < 250.0;
    ui.vertical(|ui| {
        if narrow {
            ui.add(egui::Label::new(label).truncate());
        }
        ui.horizontal(|ui| {
            if !narrow {
                ui.add(egui::Label::new(label).truncate());
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Right-to-left insertion: plus sits on the right, then the number, then minus,
                // so the row reads `− 13 +` on every width.
                let can_up = step_target(*value, 1, min, max, step).is_some();
                if ui
                    .add_enabled(can_up, egui::Button::new("+").min_size(egui::vec2(24.0, 20.0)))
                    .clicked()
                {
                    step_direction = 1;
                }
                if let Some(unit) = unit {
                    ui.add(egui::Label::new(egui::RichText::new(unit).weak()).truncate());
                }
                // The box is as wide as the digits it holds, then grows as they are typed.
                // A fixed share of the card made "13" sit alone in a wide empty box.
                // TextEdit lays single-line text out in the monospace face. Measure with that
                // same face, and leave room for three digits plus the caret and inner margin.
                let font = egui::TextStyle::Monospace.resolve(ui.style());
                let widest = [edit.text.as_str(), "000"]
                    .into_iter()
                    .map(|text| {
                        ui.painter()
                            .layout_no_wrap(
                                text.to_owned(),
                                font.clone(),
                                egui::Color32::PLACEHOLDER,
                            )
                            .size()
                            .x
                    })
                    .fold(0.0_f32, f32::max);
                let input_width = (widest + 20.0).clamp(34.0, 120.0);
                let response = ui.add(
                    egui::TextEdit::singleline(&mut edit.text)
                        .id(id.with("input"))
                        .desired_width(input_width),
                );
                let can_down = step_target(*value, -1, min, max, step).is_some();
                if ui
                    .add_enabled(can_down, egui::Button::new("−").min_size(egui::vec2(24.0, 20.0)))
                    .clicked()
                {
                    step_direction = -1;
                }
                if focus {
                    response.request_focus();
                }
                if response.gained_focus() {
                    edit.error = None;
                }
                let (enter, escape) = ui.ctx().input(|input| {
                    (input.key_pressed(egui::Key::Enter), input.key_pressed(egui::Key::Escape))
                });
                let enter = enter && (response.has_focus() || response.lost_focus());
                let escape = escape && (response.has_focus() || response.lost_focus());
                let save = super::save_pressed(
                    &crate::configure::input_facts::InputFacts::capture(ui.ctx()),
                );
                if was_focused && (enter || escape || save || response.lost_focus()) {
                    if escape {
                        edit.text = conf::number_literal(*value);
                        edit.error = None;
                        reset_caret = true;
                    } else {
                        match parse(&edit.text, min, max, whole) {
                            Some(next) => {
                                if next != *value {
                                    *value = next;
                                    changed = true;
                                }
                                edit.error = None;
                            }
                            None => edit.error = Some(range_error(min, max, whole)),
                        }
                        edit.text = conf::number_literal(*value);
                        reset_caret = true;
                    }
                    if enter || escape {
                        response.surrender_focus();
                        edit.focused = false;
                        text_focused = false;
                    } else if response.lost_focus() {
                        edit.focused = false;
                        text_focused = false;
                    } else {
                        edit.focused = response.has_focus();
                        text_focused = edit.focused;
                    }
                } else {
                    edit.focused = response.has_focus();
                    text_focused = edit.focused;
                }
            });
        });
    });

    if step_direction != 0
        && let Some(next) = step_target(*value, step_direction, min, max, step)
    {
        *value = next;
        changed = true;
        edit.text = conf::number_literal(next);
        edit.error = None;
        reset_caret = true;
        if !text_focused {
            edit.focused = false;
        }
    }
    if reset_caret {
        super::caret_to_end(ui.ctx(), id.with("input"), &edit.text);
    }

    if let Some(message) = &edit.error {
        ui.colored_label(ui.visuals().error_fg_color, message);
    }
    drafts.0.insert(id, edit);
    changed
}

#[cfg(test)]
#[path = "settings_number_tests.rs"]
mod tests;
