//! Event claims made through the shared input facts: key queries, swallowing and clipboard.

use egui::{Event, Key, Modifiers};

use super::InputFacts;
use crate::configure::input::InputEvent;

impl InputFacts<'_> {
    /// Whether a key press arrived this frame, matching egui's `key_pressed`.
    pub(crate) fn pressed(&self, key: impl Into<crate::configure::input::Key>) -> bool {
        let key = key.into();
        self.events.borrow().iter().any(|event| {
            matches!(event, InputEvent::Key { key: pressed_key, pressed: true, .. } if *pressed_key == key)
        })
    }

    pub(crate) fn any_event(&self, matches: impl FnMut(&InputEvent) -> bool) -> bool {
        self.events.borrow().iter().any(matches)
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
        let before = self.events.borrow().len();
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
        self.events.borrow().len() != before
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
        let modifiers = self.ctx.input(|input| input.modifiers);
        let egui_key: Key = key.into();
        self.events.borrow_mut().retain(|event| !claimed_press(event, neutral_modifiers, key));
        self.ctx.input_mut(|input| {
            input.consume_key(modifiers, egui_key);
        });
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
        let modifiers: Modifiers = neutral_modifiers.into();
        let key: Key = neutral_key.into();
        let Some(typed) = self.ctx.input_mut(|input| {
            if !input.consume_key(modifiers, key) {
                return None;
            }
            let typed = input.events.iter().find_map(|event| match event {
                Event::Text(text) if text.eq_ignore_ascii_case(key.name()) => Some(text.clone()),
                _ => None,
            });
            if let Some(typed) = &typed {
                input.events.retain(|event| !matches!(event, Event::Text(text) if text == typed));
            }
            Some(typed)
        }) else {
            return false;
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
        let mut refused: Vec<Event> = Vec::new();
        {
            let mut events = self.events.borrow_mut();
            let mut source = self.source_events.borrow_mut();
            let mut kept_events = Vec::with_capacity(events.len());
            let mut kept_source = Vec::with_capacity(source.len());
            for (event, original) in events.drain(..).zip(source.drain(..)) {
                if keep(&event) {
                    kept_events.push(event);
                    kept_source.push(original);
                } else {
                    refused.push(original);
                }
            }
            *events = kept_events;
            *source = kept_source;
        }
        if refused.is_empty() {
            return;
        }
        self.ctx.input_mut(|input| {
            for event in &refused {
                if let Some(at) = input.events.iter().position(|kept| kept == event) {
                    input.events.remove(at);
                }
            }
        });
    }

    /// Put text on the system clipboard through the context the facts came from.
    pub(crate) fn copy_text(&self, text: String) {
        self.ctx.copy_text(text);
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
