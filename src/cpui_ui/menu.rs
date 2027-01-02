//! Menu bar and command keys for the CPUI shell.
//!
//! Only commands that work without egui live here. Clipboard, find, go-to and settings still
//! belong to the egui shell and arrive once their CPUI panels exist.

use crate::App;
use crate::i18n;
use cpui::{Keymap, Ui};

cpui::actions! {
    /// Commands reachable from the CPUI menu bar and its keymap.
    pub(crate) enum ShellAction {
        New = "silens.new",
        Open = "silens.open",
        OpenFolder = "silens.open-folder",
        Save = "silens.save",
        SaveAs = "silens.save-as",
        CloseTab = "silens.close-tab",
        Quit = "silens.quit",
        Undo = "silens.undo",
        Redo = "silens.redo",
        Wrap = "silens.wrap",
    }
}

/// Keys bound to the shell commands; `mod` is Command on macOS and Control elsewhere.
pub(crate) fn keymap() -> Keymap {
    Keymap::new()
        .bind("mod-n", ShellAction::New)
        .bind("mod-o", ShellAction::Open)
        .bind("mod-s", ShellAction::Save)
        .bind("mod-shift-s", ShellAction::SaveAs)
        .bind("mod-w", ShellAction::CloseTab)
        .bind("mod-q", ShellAction::Quit)
        .bind("mod-z", ShellAction::Undo)
        .bind("mod-shift-z", ShellAction::Redo)
        .bind("mod-y", ShellAction::Redo)
}

const ALL: [ShellAction; 10] = [
    ShellAction::New,
    ShellAction::Open,
    ShellAction::OpenFolder,
    ShellAction::Save,
    ShellAction::SaveAs,
    ShellAction::CloseTab,
    ShellAction::Quit,
    ShellAction::Undo,
    ShellAction::Redo,
    ShellAction::Wrap,
];

/// Draws the menu bar and runs at most the first triggered command of this pass.
pub(crate) fn ui(app: &mut App, ui: &mut Ui<'_>) {
    ui.menu_bar().children(|ui| {
        ui.menu(i18n::t("menu-file")).children(|ui| {
            ui.menu_item(i18n::t("menu-file-new")).action(ShellAction::New);
            ui.menu_item(i18n::t("menu-file-open")).action(ShellAction::Open);
            ui.menu_item(i18n::t("menu-file-open_folder")).action(ShellAction::OpenFolder);
            ui.menu_separator();
            ui.menu_item(i18n::t("menu-file-save")).action(ShellAction::Save);
            ui.menu_item(i18n::t("menu-file-save_as")).action(ShellAction::SaveAs);
            ui.menu_separator();
            ui.menu_item(i18n::t("menu-file-close_tab")).action(ShellAction::CloseTab);
            ui.menu_item(i18n::t("menu-file-quit")).action(ShellAction::Quit);
        });
        ui.menu(i18n::t("menu-edit")).children(|ui| {
            ui.menu_item(i18n::t("menu-edit-undo")).action(ShellAction::Undo);
            ui.menu_item(i18n::t("menu-edit-redo")).action(ShellAction::Redo);
        });
        ui.menu(i18n::t("menu-view")).children(|ui| {
            ui.menu_item(i18n::t("view-wrap")).checked(app.body_wrap()).action(ShellAction::Wrap);
        });
    });
    if let Some(action) = ALL.into_iter().find(|&action| ui.action(action)) {
        run(app, ui, action);
    }
}

fn run(app: &mut App, ui: &mut Ui<'_>, action: ShellAction) {
    match action {
        ShellAction::New => app.new_untitled(),
        ShellAction::Open => {
            if let Some(path) = crate::app::ui::file_dialog::pick_file() {
                app.open(path);
            }
        }
        ShellAction::OpenFolder => {
            if let Some(path) = crate::app::ui::file_dialog::pick_folder() {
                app.open(path);
            }
        }
        ShellAction::Save if app.editable() => {
            app.run(crate::app::op::Op::Save);
        }
        ShellAction::SaveAs if app.editable() => app.save_as(),
        ShellAction::Save | ShellAction::SaveAs => {
            app.notice_info(i18n::t("notice-read-only-view"));
        }
        ShellAction::CloseTab => {
            if app.tabs.get(app.active).is_some() {
                app.request_close(app.active);
            }
        }
        ShellAction::Quit => {
            if app.any_dirty() {
                app.pending = Some(crate::Pending::Quit);
            } else {
                super::shutdown(app);
                ui.quit();
            }
        }
        ShellAction::Undo if app.editable() => app.undo_in_model(true),
        ShellAction::Redo if app.editable() => app.undo_in_model(false),
        ShellAction::Undo | ShellAction::Redo => {}
        ShellAction::Wrap => toggle_wrap(app),
    }
}

fn toggle_wrap(app: &mut App) {
    let on = !app.body_wrap();
    if on && let Some(state) = app.state.get_mut(app.active) {
        state.view.nowrap = false;
    }
    app.settings.wrap = on;
    app.typography_changed = true;
    app.settings.save_view();
}
