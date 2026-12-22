//! Keyboard recording for settings: a row writes the same `settings.keys` entries as the file.

use super::keymap::{BINDABLE, Chord};
use crate::*;

#[derive(Clone)]
pub(crate) struct ShortcutPrompt {
    pub(crate) action: &'static str,
    pub(crate) other: String,
    pub(crate) chord: String,
}

pub(super) fn any_hit(app: &App, hit: &dyn Fn(&str) -> bool) -> bool {
    BINDABLE.iter().any(|name| {
        hit(name)
            || hit(&action_label(name))
            || app.settings.keys.get(*name).is_some_and(|chord| hit(chord))
    })
}

/// Take a key for the row being recorded. Returns whether the keystroke belonged to
/// recording, so the page must not also treat it as its own Escape.
pub(super) fn capture(app: &mut App, ctx: &egui::Context) -> bool {
    let Some(name) = app.settings_page.recording else { return false };
    let Some((key, modifiers)) = ctx.input(|input| {
        input.events.iter().rev().find_map(|event| match event {
            egui::Event::Key { key, pressed: true, modifiers, .. } => Some((*key, *modifiers)),
            _ => None,
        })
    }) else {
        return false;
    };
    if key == egui::Key::Escape && !modifiers.command && !modifiers.alt && !modifiers.shift {
        app.settings_page.recording = None;
        return true;
    }
    let Some(chord) = chord_text(key, modifiers) else { return true };
    let other = app
        .settings
        .keys
        .iter()
        .find(|(other, written)| *other != name && Chord::parse(written) == Chord::parse(&chord))
        .map(|(other, _)| other.clone());
    app.settings_page.recording = None;
    if let Some(other) = other {
        app.settings_page.pending_shortcut = Some(ShortcutPrompt { action: name, other, chord });
    } else {
        app.settings.keys.insert(name.to_owned(), chord);
        app.persist();
    }
    true
}

fn chord_text(key: egui::Key, modifiers: egui::Modifiers) -> Option<String> {
    let mut parts = Vec::new();
    if modifiers.command {
        parts.push("ctrl".to_owned());
    }
    if modifiers.alt {
        parts.push("alt".to_owned());
    }
    if modifiers.shift {
        parts.push("shift".to_owned());
    }
    parts.push(key.name().to_ascii_lowercase());
    let text = parts.join("+");
    Chord::parse(&text).map(|_| text)
}

pub(super) fn rows(app: &mut App, ui: &mut egui::Ui, hit: &dyn Fn(&str) -> bool) {
    let mut start: Option<&'static str> = None;
    let mut clear: Option<&'static str> = None;
    let mut replace = false;
    let mut cancel = false;
    let visible: Vec<(&'static str, String, Option<String>)> = BINDABLE
        .iter()
        .filter_map(|name| {
            let label = action_label(name);
            let bound = app.settings.keys.get(*name).cloned();
            let shown = hit(name) || hit(&label) || bound.as_deref().is_some_and(hit);
            shown.then_some((*name, label, bound))
        })
        .collect();
    if visible.is_empty() && app.settings_page.pending_shortcut.is_none() {
        return;
    }
    ui.add_space(6.0);
    ui.strong(i18n::t("settings-shortcuts"));
    for (name, label, bound) in visible {
        let listening = app.settings_page.recording == Some(name);
        let mut record_clicked = false;
        let mut clear_clicked = false;
        ui.horizontal(|ui| {
            ui.label(&label);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if listening {
                    ui.label(i18n::t("settings-shortcut-listening"));
                } else {
                    if bound.is_some()
                        && ui.small_button(i18n::t("settings-shortcut-clear")).clicked()
                    {
                        clear_clicked = true;
                    }
                    if ui.small_button(i18n::t("settings-shortcut-record")).clicked() {
                        record_clicked = true;
                    }
                    ui.label(
                        bound.clone().unwrap_or_else(|| i18n::t("settings-shortcut-built-in")),
                    );
                }
            });
        });
        if record_clicked {
            start = Some(name);
        }
        if clear_clicked {
            clear = Some(name);
        }
    }
    if let Some(prompt) = app.settings_page.pending_shortcut.clone() {
        let other = action_label(&prompt.other);
        let message =
            i18n::tf("settings-shortcut-conflict", &[("name", crate::i18n::Val::Str(other))]);
        ui.add_space(6.0);
        ui.colored_label(
            theme::active().accent,
            format!("{}: {} — {message}", action_label(prompt.action), prompt.chord),
        );
        ui.horizontal(|ui| {
            if ui.button(i18n::t("settings-shortcut-replace")).clicked() {
                replace = true;
            }
            if ui.button(i18n::t("settings-shortcut-cancel")).clicked() {
                cancel = true;
            }
        });
    }
    if let Some(name) = clear {
        app.settings.keys.remove(name);
        app.persist();
    }
    if let Some(name) = start {
        app.settings_page.recording = Some(name);
        app.settings_page.pending_shortcut = None;
    }
    if cancel {
        app.settings_page.pending_shortcut = None;
    }
    if replace && let Some(prompt) = app.settings_page.pending_shortcut.take() {
        app.settings.keys.remove(&prompt.other);
        app.settings.keys.insert(prompt.action.to_owned(), prompt.chord);
        app.persist();
    }
}

fn action_label(name: &str) -> String {
    let key = match name {
        "save" => "menu-file-save",
        "save_as" => "menu-file-save_as",
        "open_file" => "menu-file-open",
        "open_folder" => "menu-file-open_folder",
        "close" => "menu-file-close_tab",
        "quit" => "menu-file-quit",
        "undo" => "menu-edit-undo",
        "redo" => "menu-edit-redo",
        "copy" => "menu-copy",
        "cut" => "menu-cut",
        "select_all" => "menu-edit-select_all",
        "wrap" => "view-wrap",
        "find" => "menu-edit-find",
        "goto" => "menu-edit-goto",
        "fold" => "menu-fold-block",
        "unfold_all" => "menu-unfold-all",
        _ => return name.to_owned(),
    };
    i18n::t(key)
}

#[cfg(test)]
#[path = "settings_shortcuts_tests.rs"]
mod tests;
