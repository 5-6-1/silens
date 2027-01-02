//! Event claims made through the shared input facts: key queries, swallowing and clipboard.

use super::{Backend, InputFacts};
use crate::configure::input::InputEvent;

impl InputFacts<'_> {
    /// Whether a key press arrived this frame, matching egui's `key_pressed`.
    pub(crate) fn pressed(&self, key: impl Into<crate::configure::input::Key>) -> bool {
        let key = key.into();
        self.events().iter().any(|event| {
            matches!(event, InputEvent::Key { key: pressed_key, pressed: true, .. } if *pressed_key == key)
        })
    }

    pub(crate) fn any_event(&self, matches: impl FnMut(&InputEvent) -> bool) -> bool {
        self.events().iter().any(matches)
    }

    /// Whether Helix insert mode sent its Ctrl-x completion chord as a cut event.
    pub(crate) fn has_cut(&self) -> bool {
        self.any_event(|event| matches!(event, InputEvent::Cut))
    }

    /// Whether a text field would have received typed text this frame.
    pub(crate) fn has_typed(&self) -> bool {
        self.any_event(|event| {
            matches!(event, InputEvent::Text(_) | InputEvent::Paste(_) | InputEvent::ImeCommit(_))
        })
    }

    /// Drop the events a document could act on: keys, text, paste, cut.
    pub(crate) fn swallow_editing(&self) {
        self.retain(|event| {
            !matches!(
                event,
                InputEvent::Key { .. }
                    | InputEvent::Text(_)
                    | InputEvent::Paste(_)
                    | InputEvent::Cut
            )
        });
    }

    /// Drop everything a live rename field would act on, IME included.
    pub(crate) fn swallow_rename(&self) {
        self.retain(|event| {
            !matches!(
                event,
                InputEvent::Key { .. }
                    | InputEvent::Text(_)
                    | InputEvent::Paste(_)
                    | InputEvent::Cut
                    | InputEvent::ImePreedit(_)
                    | InputEvent::ImeCommit(_)
            )
        });
    }

    /// Drop everything an active snippet placeholder would act on.
    pub(crate) fn swallow_snippet(&self) {
        self.retain(|event| {
            !matches!(
                event,
                InputEvent::Key { .. }
                    | InputEvent::Text(_)
                    | InputEvent::Paste(_)
                    | InputEvent::Cut
                    | InputEvent::Copy
                    | InputEvent::ImePreedit(_)
                    | InputEvent::ImeCommit(_)
            )
        });
    }

    /// Drop the keys and text a non-editable page cannot take, answering whether any arrived.
    pub(crate) fn swallow_read_only_typing(&self) -> bool {
        let before = self.events().len();
        self.retain(|event| {
            let typed = match event {
                InputEvent::Text(text) => !text.is_empty(),
                InputEvent::Paste(_) | InputEvent::Cut => true,
                InputEvent::Key { key, .. } => {
                    matches!(
                        key,
                        crate::configure::input::Key::Backspace
                            | crate::configure::input::Key::Delete
                            | crate::configure::input::Key::Enter
                            | crate::configure::input::Key::Tab
                    )
                }
                _ => false,
            };
            !typed
        });
        self.events().len() != before
    }

    /// Drop the cut event Helix insert mode sends as its completion chord.
    pub(crate) fn drop_cut(&self) {
        self.retain(|event| !matches!(event, InputEvent::Cut));
    }

    /// Drop every press of `key`, whatever chord it was part of.
    pub(crate) fn drop_pressed_key(&self, key: impl Into<crate::configure::input::Key>) {
        let key = key.into();
        self.retain(|event| {
            !matches!(event, InputEvent::Key { key: pressed, pressed: true, .. } if *pressed == key)
        });
    }

    /// Consume one key chord the language layer claimed, as egui's `consume_key` would.
    pub(crate) fn consume(&self, key: impl Into<crate::configure::input::Key>) {
        let key = key.into();
        let neutral_modifiers = self.modifiers();
        self.retain(|event| !claimed_press(event, neutral_modifiers, key));
        let modifiers: egui::Modifiers = neutral_modifiers.into();
        let egui_key: egui::Key = key.into();
        self.backend.consume_key(modifiers, egui_key);
    }

    /// Take one formatting chord and the character it would have typed out of the frame.
    ///
    /// Returns whether the chord was there. The typed character is found after the key press has
    /// been consumed, the same way the formatting layer always removed it.
    pub(crate) fn consume_chord(
        &self, modifiers: impl Into<crate::configure::input::Modifiers>,
        key: impl Into<crate::configure::input::Key>,
    ) -> bool {
        let neutral_modifiers = modifiers.into();
        let neutral_key = key.into();
        let typed = match &self.backend {
            Backend::Egui { .. } => {
                let modifiers: egui::Modifiers = neutral_modifiers.into();
                let key: egui::Key = neutral_key.into();
                let Some(typed) = self.backend.consume_chord(modifiers, key) else {
                    return false;
                };
                typed
            }
            Backend::Neutral => {
                let state = self.state.borrow();
                if !state
                    .events
                    .iter()
                    .any(|event| claimed_press(event, neutral_modifiers, neutral_key))
                {
                    return false;
                }
                state.events.iter().find_map(|event| match event {
                    InputEvent::Text(text) if text.eq_ignore_ascii_case(neutral_key.name()) => {
                        Some(text.clone())
                    }
                    _ => None,
                })
            }
        };
        self.retain(|event| {
            !claimed_press(event, neutral_modifiers, neutral_key)
                && !matches!(event, InputEvent::Text(text) if typed.as_deref() == Some(text.as_str()))
        });
        true
    }

    /// Drop the events `keep` refuses from both the frontend and the retained snapshot.
    ///
    /// `keep` runs once per retained-snapshot event, so a layer that collects what it consumed
    /// while filtering cannot collect the same event twice; the frontend then drops exactly the
    /// raw events that were refused there.
    pub(crate) fn retain(&self, mut keep: impl FnMut(&InputEvent) -> bool) {
        let refused = {
            let mut state = self.state.borrow_mut();
            self.backend.retain(&mut state.events, &mut keep)
        };
        self.backend.forget(&refused);
    }

    /// Put text on the system clipboard through the frontend the facts came from.
    pub(crate) fn copy_text(&self, text: String) {
        match &self.backend {
            Backend::Egui { ctx, .. } => ctx.copy_text(text),
            Backend::Neutral => self.copied.borrow_mut().push(text),
        }
    }
}

/// Whether `event` is the key press egui's `consume_key` would claim for `modifiers` + `key`.
fn claimed_press(
    event: &InputEvent, modifiers: crate::configure::input::Modifiers,
    key: crate::configure::input::Key,
) -> bool {
    matches!(
        event,
        InputEvent::Key { key: pressed, modifiers: event_modifiers, pressed: true }
            if *pressed == key && event_modifiers.matches_logically(modifiers)
    )
}
