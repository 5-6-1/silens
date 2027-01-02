//! Recording a shortcut edits one Keys row of the draft; nothing is applied until the file is saved.
//!
//! The row is the unit, not a built-in action: a hand-written binding gets the same recorder and
//! the same conflict rules as a menu shortcut.

use super::keymap;
use crate::configure::conf::{ConfigDocument, Item, Setting, SettingValue};
use crate::configure::input_facts::InputFacts;
use crate::settings::settings::draft::Draft;
use crate::{i18n, theme};

#[derive(Clone)]
struct Pending {
    action: usize,
    other: usize,
    chord: String,
}

/// Where the keyboard recorder is: waiting for a chord, or waiting for a conflict decision.
#[derive(Default)]
pub(crate) struct Recorder {
    listening: Option<usize>,
    pending: Option<Pending>,
    changed: bool,
}

impl Recorder {
    pub(crate) fn active(&self) -> bool {
        self.listening.is_some() || self.pending.is_some()
    }

    pub(crate) fn take_changed(&mut self) -> bool {
        std::mem::take(&mut self.changed)
    }
}

fn key_at(document: &ConfigDocument, line: usize) -> Option<String> {
    document.sections.iter().flat_map(|section| &section.items).find_map(|item| {
        let Item::Setting(setting) = item else { return None };
        (setting.line == line).then(|| setting.key.clone())
    })
}

fn chords_at(document: &ConfigDocument, line: usize) -> Option<Vec<String>> {
    document.sections.iter().flat_map(|section| &section.items).find_map(|item| {
        let Item::Setting(setting) = item else { return None };
        if setting.line != line {
            return None;
        }
        match &setting.value {
            SettingValue::Keys(chords) => Some(chords.clone()),
            _ => None,
        }
    })
}

fn literal_for(key: &str, chords: &[String]) -> String {
    if let Some(binding) = keymap::named_by(key)
        && let Some(replacement) = keymap::override_chords(binding, chords)
    {
        return replacement;
    }
    keymap::chord_literal(chords)
}

fn write_chords(draft: &mut Draft, line: usize, key: &str, chords: &[String]) -> bool {
    draft.set_literal(line, &literal_for(key, chords))
}

/// Every other Keys row that already uses `chord`. Built-in and hand-written actions share it.
fn conflicts(document: &ConfigDocument, target: usize, chord: &str) -> Vec<usize> {
    document
        .sections
        .iter()
        .flat_map(|section| &section.items)
        .filter_map(|item| match item {
            Item::Setting(setting) if setting.line != target => match &setting.value {
                SettingValue::Keys(chords)
                    if chords.iter().any(|known| keymap::same_chord(known, chord)) =>
                {
                    Some(setting.line)
                }
                _ => None,
            },
            _ => None,
        })
        .collect()
}

/// Consume this frame's keyboard events while recording; a conflict waits for its buttons.
pub(crate) fn capture(recorder: &mut Recorder, draft: &mut Option<Draft>, input: &InputFacts<'_>) {
    if !recorder.active() {
        return;
    }
    let pressed = {
        let events = input.events();
        events.iter().rev().find_map(|event| match event {
            crate::configure::input::InputEvent::Key { key, pressed: true, modifiers } => {
                Some((*key, *modifiers))
            }
            _ => None,
        })
    };
    input.retain(|event| {
        !matches!(
            event,
            crate::configure::input::InputEvent::Key { .. }
                | crate::configure::input::InputEvent::Text(_)
                | crate::configure::input::InputEvent::Paste(_)
        )
    });
    let Some((key, modifiers)) = pressed else { return };
    if key == crate::configure::input::Key::Escape
        && !modifiers.command
        && !modifiers.alt
        && !modifiers.shift
    {
        recorder.listening = None;
        recorder.pending = None;
        return;
    }
    if recorder.pending.is_some() {
        return;
    }
    let Some(line) = recorder.listening else { return };
    let Some(chord) = keymap::chord_text(key.into(), modifiers.into()) else { return };
    let Some(draft) = draft.as_mut() else {
        recorder.listening = None;
        return;
    };
    let document = draft.document();
    let Some(written) = chords_at(&document, line) else {
        recorder.listening = None;
        return;
    };
    if written.iter().any(|known| keymap::same_chord(known, &chord)) {
        recorder.listening = None;
        return;
    }
    recorder.listening = None;
    let others = conflicts(&document, line, &chord);
    if let Some(&other) = others.first() {
        recorder.pending = Some(Pending { action: line, other, chord });
    } else if let Some(key) = key_at(&document, line) {
        recorder.changed |= write_chords(draft, line, &key, std::slice::from_ref(&chord));
    }
}

fn replacement(draft: &mut Draft, pending: &Pending) -> bool {
    let document = draft.document();
    let Some(key) = key_at(&document, pending.action) else { return false };
    let others = conflicts(&document, pending.action, &pending.chord);
    let mut changed =
        write_chords(draft, pending.action, &key, std::slice::from_ref(&pending.chord));
    for line in others {
        let Some(other_key) = key_at(&document, line) else { continue };
        let Some(chords) = chords_at(&document, line) else { continue };
        let remaining: Vec<String> =
            chords.into_iter().filter(|known| !keymap::same_chord(known, &pending.chord)).collect();
        changed |= write_chords(draft, line, &other_key, &remaining);
    }
    changed
}

fn label(key: &str) -> String {
    keymap::named_by(key).map_or_else(|| key.to_owned(), |binding| i18n::t(binding.label))
}

/// Record / clear buttons and the inline conflict prompt for one Keys row.
pub(crate) fn controls(
    ui: &mut egui::Ui, draft: &mut Draft, setting: &Setting, recorder: &mut Recorder,
) -> bool {
    let SettingValue::Keys(chords) = &setting.value else { return false };
    let line = setting.line;
    let mut changed = false;
    let listening = recorder.listening == Some(line);
    let pending = recorder.pending.clone().filter(|pending| pending.action == line);
    // The caller puts this inside the shortcut field's right-to-left row, so everything drawn
    // here stays beside the shortcut instead of adding another line to the card.
    if listening {
        ui.label(i18n::t("settings-shortcut-listening"));
    } else if pending.is_none() {
        let customized = match keymap::named_by(&setting.key) {
            Some(binding) => keymap::override_chords(binding, chords).is_some(),
            None => !chords.is_empty(),
        };
        if customized && ui.small_button(i18n::t("settings-shortcut-clear")).clicked() {
            changed |= write_chords(draft, line, &setting.key, &[]);
            recorder.pending = None;
        }
        if ui.small_button(i18n::t("settings-shortcut-record")).clicked() {
            recorder.listening = Some(line);
            recorder.pending = None;
        }
    }
    if let Some(pending) = pending {
        let other = key_at(&draft.document(), pending.other).map(|key| label(&key));
        if let Some(other) = other {
            let message =
                i18n::tf("settings-shortcut-conflict", &[("name", i18n::Val::Str(other))]);
            let mut decided = false;
            let conflict = format!("{}: {} — {message}", label(&setting.key), pending.chord);
            if ui.button(i18n::t("settings-shortcut-cancel")).clicked() {
                decided = true;
            }
            if ui.button(i18n::t("settings-shortcut-replace")).clicked() {
                changed |= replacement(draft, &pending);
                decided = true;
            }
            ui.add(
                egui::Label::new(egui::RichText::new(&conflict).color(theme::active().accent))
                    .truncate(),
            )
            .on_hover_text(conflict);
            if decided {
                recorder.pending = None;
            }
        } else {
            recorder.pending = None;
        }
    }
    if changed {
        recorder.changed = true;
    }
    changed
}

#[cfg(test)]
#[path = "settings_shortcut_tests.rs"]
mod tests;
