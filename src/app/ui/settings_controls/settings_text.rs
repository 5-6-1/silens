//! Text rows keep a draft while focused; Enter or blur commits it and Escape withdraws it.

#[cfg(test)]
use crate::settings::settings::fields::Field;
use crate::*;

#[derive(Clone, Default)]
struct Draft {
    text: String,
    focused: bool,
}

/// The in-progress text drafts on one settings page, keyed by row control id.
#[derive(Default)]
pub(crate) struct Drafts(std::collections::HashMap<egui::Id, Draft>);

struct Row<'a> {
    label: &'a str,
    show: Option<String>,
    pick: Option<crate::configure::conf::Pick>,
    filter: Option<String>,
    width: f32,
}

/// The parsed document fields of one text row.
pub(crate) struct DocumentRow<'a> {
    pub(crate) line: usize,
    pub(crate) label: &'a str,
    pub(crate) show: Option<&'a str>,
    pub(crate) pick: Option<crate::configure::conf::Pick>,
    pub(crate) filter: Option<&'a str>,
}

#[cfg(test)]
fn draft_id(field: &Field) -> egui::Id {
    egui::Id::unique(("settings-text", field.key))
}

/// Draw a free-form text row. Nothing is written until the reader commits the draft.
#[cfg(test)]
pub(super) fn text_control(
    ui: &mut egui::Ui, drafts: &mut Drafts, field: &Field, label: &str, value: &mut String,
) -> bool {
    let id = draft_id(field);
    let row = Row {
        label,
        show: field.placeholder_key().map(i18n::t),
        pick: field.pick(),
        filter: field.filter_key().map(i18n::t),
        width: if field.pick().is_some() { 240.0 } else { 300.0 },
    };
    text_row(ui, drafts, id, value, &row, |_| false).0
}

/// A text input from a parsed document node. `show` is only the empty-field placeholder;
/// `filter` is handed to the file picker as written.
pub(crate) fn document_control(
    ui: &mut egui::Ui, drafts: &mut Drafts, value: &mut String, fields: DocumentRow<'_>,
) -> bool {
    let id = egui::Id::unique(("settings-document-text", fields.line));
    let row = Row {
        label: fields.label,
        show: fields.show.map(str::to_owned),
        pick: fields.pick,
        filter: fields.filter.map(str::to_owned),
        width: 300.0,
    };
    text_row(ui, drafts, id, value, &row, |_| false).0
}

/// A text row with extra controls drawn inside the same right-aligned line.
pub(crate) fn document_control_with(
    ui: &mut egui::Ui, drafts: &mut Drafts, line: usize, label: &str, value: &mut String,
    width: f32, extra: impl FnOnce(&mut egui::Ui) -> bool,
) -> (bool, bool) {
    let row = Row { label, show: None, pick: None, filter: None, width };
    text_row(ui, drafts, egui::Id::unique(("settings-document-text", line)), value, &row, extra)
}

fn text_row(
    ui: &mut egui::Ui, drafts: &mut Drafts, id: egui::Id, value: &mut String, row: &Row<'_>,
    extra: impl FnOnce(&mut egui::Ui) -> bool,
) -> (bool, bool) {
    let mut draft = drafts.0.remove(&id).unwrap_or_default();
    let was_focused = draft.focused;
    if !was_focused {
        draft.text = value.clone();
    }
    let mut changed = false;
    let mut extra_changed = false;
    let mut reset_caret = false;
    ui.horizontal(|ui| {
        ui.add(egui::Label::new(row.label).truncate());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let mut picked = None;
            if let Some(kind) = row.pick
                && ui.button(pick_button(kind)).clicked()
            {
                picked = Some(kind);
            }
            let mut edit = egui::TextEdit::singleline(&mut draft.text)
                .id(id.with("input"))
                .desired_width(row.width);
            if let Some(show) = &row.show {
                edit = edit.hint_text(show.as_str());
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
            let save =
                super::save_pressed(&crate::configure::input_facts::InputFacts::capture(ui.ctx()));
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
            extra_changed = extra(ui);
            if let Some(kind) = picked {
                let chosen = match kind {
                    crate::configure::conf::Pick::File => {
                        crate::app::file_dialog::pick_file_with_filter(row.filter.as_deref())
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
    drafts.0.insert(id, draft);
    (changed, extra_changed)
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
