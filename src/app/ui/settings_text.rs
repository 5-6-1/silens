//! Text rows keep a draft while focused; Enter or blur commits it and Escape withdraws it.

#[cfg(test)]
use crate::settings::settings::fields::Field;
use crate::*;

#[derive(Clone, Default)]
struct Draft {
    text: String,
    focused: bool,
}

#[cfg(test)]
fn draft_id(field: &Field) -> egui::Id {
    egui::Id::unique(("settings-text", field.key))
}

/// Draw a free-form text row. Nothing is written until the reader commits the draft.
#[cfg(test)]
pub(super) fn text_control(
    ui: &mut egui::Ui, field: &Field, label: &str, value: &mut String,
) -> bool {
    let id = draft_id(field);
    text_row(
        ui,
        id,
        label,
        value,
        field.placeholder_key().map(i18n::t),
        field.pick(),
        field.filter_key().map(i18n::t),
    )
}

/// A text input from a parsed document node. `show` is only the empty-field placeholder;
/// `filter` is handed to the file picker as written.
pub(crate) fn document_control(
    ui: &mut egui::Ui, line: usize, label: &str, value: &mut String, show: Option<&str>,
    pick: Option<crate::configure::conf::Pick>, filter: Option<&str>,
) -> bool {
    text_row(
        ui,
        egui::Id::unique(("settings-document-text", line)),
        label,
        value,
        show.map(str::to_owned),
        pick,
        filter.map(str::to_owned),
    )
}

fn text_row(
    ui: &mut egui::Ui, id: egui::Id, label: &str, value: &mut String, show: Option<String>,
    pick: Option<crate::configure::conf::Pick>, filter: Option<String>,
) -> bool {
    let mut draft = ui.ctx().data(|data| data.get_temp::<Draft>(id)).unwrap_or_default();
    let was_focused = draft.focused;
    if !was_focused {
        draft.text = value.clone();
    }
    let mut changed = false;
    let mut reset_caret = false;
    ui.horizontal(|ui| {
        ui.add(egui::Label::new(label).truncate());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let mut picked = None;
            if let Some(kind) = pick
                && ui.button(pick_button(kind)).clicked()
            {
                picked = Some(kind);
            }
            let mut edit = egui::TextEdit::singleline(&mut draft.text)
                .id(id.with("input"))
                .desired_width(if pick.is_some() { 240.0 } else { 300.0 });
            if let Some(show) = &show {
                edit = edit.hint_text(show);
            }
            let response = ui.add(edit);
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
            let save = super::save_pressed(ui.ctx());
            if was_focused && (enter || escape || save || response.lost_focus()) {
                if escape {
                    draft.text = value.clone();
                    reset_caret = true;
                } else if draft.text != *value {
                    *value = draft.text.clone();
                    changed = true;
                }
                if enter || escape {
                    response.surrender_focus();
                    draft.focused = false;
                } else if response.lost_focus() {
                    draft.focused = false;
                } else {
                    draft.focused = response.has_focus();
                }
            } else {
                draft.focused = response.has_focus();
            }
            if let Some(kind) = picked {
                let chosen = match kind {
                    crate::configure::conf::Pick::File => {
                        crate::app::file_dialog::pick_file_with_filter(filter.as_deref())
                    }
                    crate::configure::conf::Pick::Folder => crate::app::file_dialog::pick_folder(),
                };
                if let Some(path) = chosen {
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
