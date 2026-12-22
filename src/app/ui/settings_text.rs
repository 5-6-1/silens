//! Text rows keep a draft while focused; Enter or blur commits it and Escape withdraws it.

use crate::settings::settings::fields::Field;
use crate::*;

#[derive(Clone, Default)]
struct Draft {
    text: String,
    focused: bool,
}

fn draft_id(field: &Field) -> egui::Id {
    egui::Id::unique(("settings-text", field.key))
}

/// Draw a free-form text row. Nothing is written until the reader commits the draft.
pub(super) fn text_control(
    ui: &mut egui::Ui, field: &Field, label: &str, value: &mut String, focus: bool,
) -> bool {
    let id = draft_id(field);
    let mut draft = ui.ctx().data(|data| data.get_temp::<Draft>(id)).unwrap_or_default();
    let was_focused = draft.focused;
    if !was_focused {
        draft.text = value.clone();
    }
    let mut changed = false;
    let mut reset_caret = false;
    ui.horizontal(|ui| {
        ui.label(label);
        let mut edit = egui::TextEdit::singleline(&mut draft.text)
            .id(id.with("input"))
            .desired_width(if field.pick().is_some() { 230.0 } else { 280.0 });
        if let Some(key) = field.placeholder_key() {
            edit = edit.hint_text(i18n::t(key));
        }
        let response = ui.add(edit);
        if focus {
            response.request_focus();
        }
        if response.has_focus() {
            ui.painter().rect_stroke(
                response.rect.expand(1.0),
                2.0,
                egui::Stroke::new(1.0, ui.visuals().selection.stroke.color),
                egui::StrokeKind::Outside,
            );
        }
        let (enter, escape) = ui.ctx().input(|input| {
            (input.key_pressed(egui::Key::Enter), input.key_pressed(egui::Key::Escape))
        });
        let enter = enter && (response.has_focus() || response.lost_focus());
        let escape = escape && (response.has_focus() || response.lost_focus());
        if was_focused && (enter || escape || response.lost_focus()) {
            if escape {
                draft.text = value.clone();
                reset_caret = true;
            } else if draft.text != *value {
                *value = draft.text.clone();
                changed = true;
            }
            if enter || escape {
                response.surrender_focus();
            }
            draft.focused = false;
        } else {
            draft.focused = response.has_focus();
        }
        if let Some(pick) = field.pick()
            && ui.button(pick_button(pick)).clicked()
        {
            let filter = field.filter_key().map(i18n::t);
            let picked = match pick {
                crate::configure::conf::Pick::File => {
                    crate::app::file_dialog::pick_file_with_filter(filter.as_deref())
                }
                crate::configure::conf::Pick::Folder => crate::app::file_dialog::pick_folder(),
            };
            if let Some(path) = picked {
                let picked = path.display().to_string();
                if picked != *value {
                    *value = picked;
                    changed = true;
                }
                draft.text = value.clone();
                draft.focused = false;
                reset_caret = true;
            }
        }
    });
    if reset_caret {
        super::caret_to_end(ui.ctx(), id.with("input"), &draft.text);
    }
    ui.ctx().data_mut(|data| data.insert_temp(id, draft));
    changed
}

fn pick_button(pick: crate::configure::conf::Pick) -> String {
    match pick {
        crate::configure::conf::Pick::File => i18n::t("settings-pick-file"),
        crate::configure::conf::Pick::Folder => i18n::t("settings-pick-folder"),
    }
}

#[cfg(test)]
#[path = "settings_text_tests.rs"]
mod tests;
