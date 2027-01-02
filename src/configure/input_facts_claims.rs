//! Event claims made through the shared input facts: key queries, swallowing and clipboard.

use super::InputFacts;
use crate::configure::input::InputEvent;

impl InputFacts<'_> {
    /// Whether a key press arrived this frame, matching the frontend's `key_pressed`.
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

    /// Consume one key chord the language layer claimed from the retained snapshot.
    pub(crate) fn consume(&self, key: impl Into<crate::configure::input::Key>) {
        let key = key.into();
        let neutral_modifiers = self.modifiers();
        self.retain(|event| !claimed_press(event, neutral_modifiers, key));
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
        let typed = {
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
        };
        self.retain(|event| {
            !claimed_press(event, neutral_modifiers, neutral_key)
                && !matches!(event, InputEvent::Text(text) if typed.as_deref() == Some(text.as_str()))
        });
        true
    }

    /// Drop the events `keep` refuses from the retained snapshot.
    pub(crate) fn retain(&self, mut keep: impl FnMut(&InputEvent) -> bool) {
        let mut state = self.state.borrow_mut();
        state.events.retain(|event| keep(event));
    }

    /// Queue text for CPUI's clipboard; the shell forwards it with `Ui::copy_text`.
    pub(crate) fn copy_text(&self, text: String) {
        self.copied.borrow_mut().push(text);
    }
}

/// Whether `event` is the key press a `consume_key` claim for `modifiers` + `key` would take.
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
