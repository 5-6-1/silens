//! CPUI shell: integrated caption, menu bar, tab strip, read-only document view and status
//! bar, plus the unsaved-changes dialog. Editing and other panels arrive in later slices.

use super::{CpuiApp, theme};
use crate::App;
use crate::i18n::{self, Val};
use cpui::{Sizing, Ui};

pub(crate) fn options() -> cpui::Options {
    cpui::Options::new("Silens")
        .size(1280.0, 800.0)
        .min_size(760.0, 480.0)
        .resizable(true)
        .keymap(super::menu::keymap())
        .integrated_title_bar(true)
}

pub(crate) fn ui(view: &mut CpuiApp, ui: &mut Ui<'_>) {
    let app = &mut view.app;
    ui.set_theme(theme::theme());
    let palette = *crate::theme::active();
    let gutter = theme::color(palette.gutter);

    caption(app, ui);
    super::menu::ui(app, ui);
    tabs(app, ui);
    let active = clamp_active(app);
    match app.state.get(active).and_then(|state| state.edit.editor.as_ref()) {
        Some(doc) => document(ui, doc, gutter),
        None => empty(ui, app),
    }
    status(ui, app, active);
    unsaved(app, ui);
}

/// Keeps the active index inside the open tabs after a tab disappears.
fn clamp_active(app: &mut App) -> usize {
    let active = app.active.min(app.tabs.len().saturating_sub(1));
    app.active = active;
    active
}

fn caption(app: &App, ui: &mut Ui<'_>) {
    let insets = ui.title_bar_insets();
    let accent = ui.theme().accent;
    let active_name = app.tabs.get(app.active).map(|tab| tab.name().to_owned());
    ui.row()
        .w_fill()
        .h(insets.height)
        .pl(insets.left.max(12.0))
        .pr(insets.right.max(8.0))
        .gap(8.0)
        .items_center()
        .drag_window()
        .children(|ui| {
            ui.text("S").text_size(16.0).text_color(accent);
            ui.text("Silens").text_size(13.0);
            if let Some(name) = active_name {
                ui.text("·").muted();
                ui.text(name).text_size(12.0).muted();
            }
        });
}

fn tabs(app: &mut App, ui: &mut Ui<'_>) {
    if app.tabs.is_empty() {
        return;
    }
    let titles: Vec<(usize, String)> =
        app.tabs.iter().enumerate().map(|(index, tab)| (index, tab.name().to_owned())).collect();
    let mut chosen = app.active.min(titles.len() - 1);
    ui.tabs(&mut chosen, &titles);
    if chosen != app.active && chosen < app.tabs.len() {
        app.active = chosen;
    }
}

/// The "unsaved changes" dialog, shared by closing a tab and closing the window.
fn unsaved(app: &mut App, ui: &mut Ui<'_>) {
    let Some(pending) = app.pending else {
        return;
    };
    if !ui.is_dialog_open("unsaved") {
        ui.open_dialog("unsaved");
    }
    let rows: Vec<(String, Option<String>)> = app
        .pending_targets(pending)
        .iter()
        .filter_map(|index| {
            let doc = app.tabs.get(*index)?;
            let folder = match doc.source() {
                crate::Source::Direct(path) => path
                    .parent()
                    .and_then(|parent| parent.file_name())
                    .map(|name| name.to_string_lossy().into_owned()),
                crate::Source::Indirect(..) => Some(i18n::t("unsaved-in-archive")),
            };
            Some((doc.name().to_owned(), folder))
        })
        .collect();
    let closing_window = matches!(pending, crate::Pending::Quit);
    let mut choice = 0u8;
    ui.dialog("unsaved").title(i18n::t("unsaved-title")).children(|ui| {
        let cost = if closing_window {
            i18n::tf("unsaved-cost-window", &[("count", Val::Num(rows.len() as f64))])
        } else {
            i18n::t("unsaved-cost-tab")
        };
        ui.text(cost).muted();
        for (name, folder) in &rows {
            ui.row().gap(6.0).children(|ui| {
                ui.text("•").muted();
                ui.text(name);
                if let Some(folder) = folder {
                    ui.text(folder).muted();
                }
            });
        }
        ui.row().gap(8.0).justify_end().children(|ui| {
            let save_label =
                if closing_window { i18n::t("unsaved-save-all") } else { i18n::t("unsaved-save") };
            if ui.button(save_label).primary().clicked() {
                choice = 1;
            }
            if ui.button(i18n::t("unsaved-dont-save")).clicked() {
                choice = 2;
            }
            if ui.button(i18n::t("unsaved-cancel")).clicked() {
                choice = 3;
            }
        });
    });
    if ui.dialog_dismissed("unsaved") {
        app.pending = None;
        return;
    }
    if choice == 0 {
        return;
    }
    match choice {
        1 => {
            let saved = match pending {
                crate::Pending::CloseTab(index) => app.save_tab(index),
                crate::Pending::Quit => app.save_all_dirty(),
            };
            if !saved {
                return;
            }
        }
        2 => {
            for index in app.pending_targets(pending) {
                app.forget_backup(index);
                if let Some(state) = app.state.get_mut(index) {
                    state.edit.dirty = false;
                }
            }
        }
        _ => {
            app.pending = None;
            ui.close_dialog("unsaved");
            return;
        }
    }
    app.pending = None;
    ui.close_dialog("unsaved");
    match pending {
        crate::Pending::CloseTab(index) => app.close(index),
        crate::Pending::Quit => {
            super::shutdown(app);
            ui.quit();
        }
    }
}

fn document(ui: &mut Ui<'_>, doc: &crate::doc_model::doc::Doc, gutter: cpui::Color) {
    let _ = ui.list(doc.line_count()).estimated_row_height(20.0).w(Sizing::FILL).h_fill().show(
        |ui, row| {
            let line = doc.line_text(row);
            ui.row().w_fill().gap(10.0).children(|ui| {
                ui.text(format!("{:>5}", row + 1)).mono().text_size(12.5).text_color(gutter);
                ui.text(line).mono().text_size(13.5);
            });
        },
    );
}

fn empty(ui: &mut Ui<'_>, app: &App) {
    ui.column().fill().p(28.0).gap(10.0).children(|ui| {
        ui.heading("Silens");
        if app.tabs.is_empty() {
            ui.text("No file is open yet.").muted();
        } else {
            ui.text("This document is not loaded into the editable buffer yet.").muted();
        }
        if let Some(notice) = app.notice_text() {
            ui.text(notice).muted();
        }
    });
}

fn status(ui: &mut Ui<'_>, app: &App, active: usize) {
    let label = app
        .active_path()
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "Untitled".to_owned());
    let lines = app
        .state
        .get(active)
        .and_then(|state| state.edit.editor.as_ref())
        .map(|doc| doc.line_count())
        .unwrap_or(0);
    ui.row().w_fill().h(26.0).px(12.0).gap(8.0).items_center().bg_surface().children(|ui| {
        ui.text(label).text_size(11.5).muted();
        ui.text(format!("{lines} lines")).text_size(11.5).muted();
        ui.text("CPUI preview").text_size(11.5).muted();
    });
}
