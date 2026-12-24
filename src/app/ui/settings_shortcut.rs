//! Recording a shortcut edits the settings draft; nothing is applied until the file is saved.

use super::keymap::{self, Binding};
use crate::configure::conf::{Item, Setting, SettingValue};
use crate::settings::settings::draft::Draft;
use crate::{i18n, theme};

#[derive(Clone)]
struct Pending {
    action: String,
    other: String,
    chord: String,
}

/// Where the keyboard recorder is: waiting for a chord, or waiting for a conflict decision.
#[derive(Default)]
pub(crate) struct Recorder {
    listening: Option<String>,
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

fn setting_line(draft: &Draft, binding: &Binding) -> Option<usize> {
    draft.document().sections.into_iter().flat_map(|section| section.items).find_map(|item| {
        let Item::Setting(setting) = item else { return None };
        (keymap::named_by(&setting.key).is_some_and(|named| named.name == binding.name))
            .then_some(setting.line)
    })
}

fn chords_in(draft: &Draft, binding: &Binding) -> Vec<String> {
    for section in draft.document().sections {
        for item in section.items {
            let Item::Setting(setting) = item else { continue };
            if !keymap::named_by(&setting.key).is_some_and(|named| named.name == binding.name) {
                continue;
            }
            if let SettingValue::Keys(chords) = setting.value {
                return chords;
            }
        }
    }
    keymap::effective_chords(binding, None)
}

fn set_chords(draft: &mut Draft, binding: &Binding, chords: &[String]) -> bool {
    let Some(line) = setting_line(draft, binding) else { return false };
    let literal = if let Some(replacement) = keymap::override_chords(binding, chords) {
        replacement
    } else {
        keymap::chord_literal(&keymap::effective_chords(binding, None))
    };
    draft.set_literal(line, &literal)
}

fn conflict(draft: &Draft, target: &Binding, chord: &str) -> Option<&'static Binding> {
    keymap::BINDABLE.iter().find(|other| {
        other.name != target.name
            && chords_in(draft, other).iter().any(|known| keymap::same_chord(known, chord))
    })
}

/// Consume this frame's keyboard events while recording; a conflict waits for its buttons.
pub(crate) fn capture(recorder: &mut Recorder, draft: &mut Option<Draft>, ctx: &egui::Context) {
    if !recorder.active() {
        return;
    }
    let pressed = ctx.input(|input| {
        input.events.iter().rev().find_map(|event| match event {
            egui::Event::Key { key, pressed: true, modifiers, .. } => Some((*key, *modifiers)),
            _ => None,
        })
    });
    ctx.input_mut(|input| {
        input.events.retain(|event| {
            !matches!(event, egui::Event::Key { .. } | egui::Event::Text(_) | egui::Event::Paste(_))
        });
    });
    let Some((key, modifiers)) = pressed else { return };
    if key == egui::Key::Escape && !modifiers.command && !modifiers.alt && !modifiers.shift {
        recorder.listening = None;
        recorder.pending = None;
        return;
    }
    if recorder.pending.is_some() {
        return;
    }
    let Some(name) = recorder.listening.clone() else { return };
    let Some(chord) = keymap::chord_text(key, modifiers) else { return };
    let Some(binding) = keymap::binding(&name) else {
        recorder.listening = None;
        return;
    };
    let Some(draft) = draft.as_mut() else {
        recorder.listening = None;
        return;
    };
    if chords_in(draft, binding).iter().any(|known| keymap::same_chord(known, &chord)) {
        recorder.listening = None;
        return;
    }
    recorder.listening = None;
    if let Some(other) = conflict(draft, binding, &chord) {
        recorder.pending =
            Some(Pending { action: binding.name.to_owned(), other: other.name.to_owned(), chord });
    } else {
        recorder.changed |= set_chords(draft, binding, std::slice::from_ref(&chord));
    }
}

fn replacement(draft: &mut Draft, pending: &Pending) -> bool {
    let (Some(target), Some(other)) =
        (keymap::binding(&pending.action), keymap::binding(&pending.other))
    else {
        return false;
    };
    let remaining: Vec<String> = chords_in(draft, other)
        .into_iter()
        .filter(|known| !keymap::same_chord(known, &pending.chord))
        .collect();
    let mut changed = set_chords(draft, target, std::slice::from_ref(&pending.chord));
    changed |= set_chords(draft, other, &remaining);
    changed
}

/// Record / clear buttons and the inline conflict prompt for one shortcut row.
pub(crate) fn controls(
    ui: &mut egui::Ui, draft: &mut Draft, setting: &Setting, binding: &Binding,
    recorder: &mut Recorder,
) -> bool {
    let SettingValue::Keys(chords) = &setting.value else { return false };
    let mut changed = false;
    let listening = recorder.listening.as_deref() == Some(binding.name);
    let pending = recorder.pending.clone().filter(|pending| pending.action == binding.name);
    // The caller puts this inside the shortcut field's right-to-left row, so everything drawn
    // here stays beside the shortcut instead of adding another line to the card.
    if listening {
        ui.label(i18n::t("settings-shortcut-listening"));
    } else if pending.is_none() {
        if keymap::override_chords(binding, chords).is_some()
            && ui.small_button(i18n::t("settings-shortcut-clear")).clicked()
        {
            changed |= set_chords(draft, binding, &[]);
            recorder.pending = None;
        }
        if ui.small_button(i18n::t("settings-shortcut-record")).clicked() {
            recorder.listening = Some(binding.name.to_owned());
            recorder.pending = None;
        }
    }
    if let Some(pending) = pending
        && let Some(other) = keymap::binding(&pending.other)
    {
        let message = i18n::tf(
            "settings-shortcut-conflict",
            &[("name", i18n::Val::Str(i18n::t(other.label)))],
        );
        let mut decided = false;
        let conflict = format!("{}: {} — {message}", i18n::t(binding.label), pending.chord);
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
    }
    if changed {
        recorder.changed = true;
    }
    changed
}

#[cfg(test)]
#[path = "settings_shortcut_tests.rs"]
mod tests;
