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
            let before = choice.clone();
            let options = fields::options(*set);
            let labels: Vec<String> =
                options.iter().map(|code| choice_label(field, code)).collect();
            let current_label = choice_label(field, choice);
            let selected = options.iter().position(|option| option == choice);
            let owner = egui::Id::unique(("settings-field", field.key));
            ui.horizontal(|ui| {
                ui.label(label);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(index) =
                        dropdown(ui, owner, &current_label, &labels, selected, focus)
                        && let Some(option) = options.get(index)
                    {
                        *choice = option.clone();
                    }
                });
            });
            *choice != before
        }
        (FieldKind::Text, Value::Text(text)) => {
            let mut changed = false;
            ui.horizontal(|ui| {
                ui.label(label);
                let mut edit = egui::TextEdit::singleline(text)
                    .desired_width(if field.pick().is_some() { 230.0 } else { 280.0 });
                if let Some(key) = field.placeholder_key() {
                    edit = edit.hint_text(i18n::t(key));
                }
                let response = ui.add(edit);
                if focus {
                    response.request_focus();
                }
                changed = response.changed();
                if let Some(pick) = field.pick()
                    && ui.button(pick_button(pick)).clicked()
                {
                    let filter = field.filter_key().map(i18n::t);
                    let picked = match pick {
                        crate::configure::conf::Pick::File => {
                            super::file_dialog::pick_file_with_filter(filter.as_deref())
                        }
                        crate::configure::conf::Pick::Folder => super::file_dialog::pick_folder(),
                    };
                    if let Some(path) = picked {
                        *text = path.display().to_string();
                        changed = true;
                    }
                }
            });
            changed
        }
        _ => false,
    }
}

fn pick_button(pick: crate::configure::conf::Pick) -> String {
    match pick {
        crate::configure::conf::Pick::File => i18n::t("settings-pick-file"),
        crate::configure::conf::Pick::Folder => i18n::t("settings-pick-folder"),
    }
}

#[derive(Clone, Default)]
struct DropdownMemory {
    open: Option<egui::Id>,
    active: usize,
}

fn dropdown_memory_id() -> egui::Id {
    egui::Id::unique("silens/settings-dropdown")
}

/// A single-choice button with a floating list: above when there is no room below, keyboard
/// driven, and closed by Escape or a click outside. Returns the picked index, if any.
pub(super) fn dropdown(
    ui: &mut egui::Ui, owner: egui::Id, current: &str, labels: &[String], selected: Option<usize>,
    focus: bool,
) -> Option<usize> {
    let mut memory = ui
        .ctx()
        .data(|data| data.get_temp::<DropdownMemory>(dropdown_memory_id()))
        .unwrap_or_default();
    let was_open = memory.open == Some(owner);
    let response = ui.add(
        egui::Button::new(format!("{current}  ▾"))
            .min_size(egui::vec2(190.0, 24.0))
            .selected(was_open),
    );
    if focus {
        response.request_focus();
    }
    let clicked_button = response.clicked();
    if clicked_button {
        response.request_focus();
        memory.open = (!was_open).then_some(owner);
        memory.active = selected.unwrap_or(0);
    }
    let mut picked = None;
    if memory.open == Some(owner) && !labels.is_empty() {
        let (up, down, home, end, enter, escape) = ui.ctx().input(|input| {
            (
                input.key_pressed(egui::Key::ArrowUp),
                input.key_pressed(egui::Key::ArrowDown),
                input.key_pressed(egui::Key::Home),
                input.key_pressed(egui::Key::End),
                input.key_pressed(egui::Key::Enter),
                input.key_pressed(egui::Key::Escape),
            )
        });
        memory.active = memory.active.min(labels.len() - 1);
        if down {
            memory.active = (memory.active + 1) % labels.len();
        } else if up {
            memory.active = (memory.active + labels.len() - 1) % labels.len();
        } else if home {
            memory.active = 0;
        } else if end {
            memory.active = labels.len() - 1;
        } else if enter {
            picked = Some(memory.active);
        }
        if escape || enter {
            memory.open = None;
        }
    }
    let drawn_open = memory.open == Some(owner);
    let mut popup_rect = egui::Rect::NOTHING;
    if drawn_open && !labels.is_empty() {
        let screen = ui.ctx().content_rect();
        let width = response.rect.width().max(200.0);
        let row_h = 24.0;
        let list_h = (labels.len() as f32 * row_h + 12.0).min(260.0);
        let gap = 4.0;
        let below = response.rect.bottom() + gap;
        let y = if below + list_h <= screen.bottom() {
            below
        } else {
            (response.rect.top() - gap - list_h).max(screen.top() + 4.0)
        };
        let area = egui::Area::new(owner.with("settings-dropdown-list"))
            .order(egui::Order::Foreground)
            .fixed_pos(egui::pos2(response.rect.left(), y))
            .show(ui.ctx(), |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.set_min_width(width);
                    egui::ScrollArea::vertical().max_height(252.0).show(ui, |ui| {
                        for (index, label) in labels.iter().enumerate() {
                            let check = if index == memory.active { "▸ " } else { "   " };
                            let text = format!("{check}{label}");
                            let row = ui.add(
                                egui::Button::selectable(selected == Some(index), text)
                                    .min_size(egui::vec2(width - 12.0, row_h)),
                            );
                            if row.clicked() {
                                picked = Some(index);
                            }
                        }
                    });
                });
            });
        popup_rect = area.response.rect;
    }
    if picked.is_some() {
        memory.open = None;
    }
    if memory.open == Some(owner)
        && !clicked_button
        && ui.ctx().input(|input| input.pointer.any_click())
        && !ui
            .ctx()
            .input(|input| input.pointer.interact_pos())
            .is_some_and(|pos| popup_rect.contains(pos))
    {
        memory.open = None;
    }
    ui.ctx().data_mut(|data| data.insert_temp(dropdown_memory_id(), memory));
    picked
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

#[cfg(test)]
#[path = "settings_dropdown_tests.rs"]
mod dropdown_tests;
