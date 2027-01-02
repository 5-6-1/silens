//! Event claims made through the shared input facts: key queries, swallowing and clipboard.

use egui::{Event, ImeEvent, Key, Modifiers};

use super::InputFacts;

impl InputFacts<'_> {
    /// Whether a key press arrived this frame, matching egui's `key_pressed`.
    pub(crate) fn pressed(&self, key: impl Into<crate::configure::input::Key>) -> bool {
        let key: Key = key.into().into();
        self.events.borrow().iter().any(|event| {
            matches!(event, Event::Key { key: pressed_key, pressed: true, .. } if *pressed_key == key)
        })
    }

    pub(crate) fn any_event(&self, matches: impl FnMut(&Event) -> bool) -> bool {
        self.events.borrow().iter().any(matches)
    }

    /// Whether Helix insert mode sent its Ctrl-x completion chord as a cut event.
    pub(crate) fn has_cut(&self) -> bool {
        self.any_event(|event| matches!(event, Event::Cut))
    }

    /// Whether a text field would have received typed text this frame.
    pub(crate) fn has_typed(&self) -> bool {
        self.any_event(|event| {
            matches!(event, Event::Text(_) | Event::Paste(_) | Event::Ime(ImeEvent::Commit(_)))
        })
    }

    /// Drop the events a document could act on: keys, text, paste, cut.
    pub(crate) fn swallow_editing(&self) {
        self.retain(|event| {
            !matches!(event, Event::Key { .. } | Event::Text(_) | Event::Paste(_) | Event::Cut)
        });
    }

    /// Drop everything a live rename field would act on, IME included.
    pub(crate) fn swallow_rename(&self) {
        self.retain(|event| {
            !matches!(
                event,
                Event::Key { .. } | Event::Text(_) | Event::Paste(_) | Event::Cut | Event::Ime(_)
            )
        });
    }

    /// Drop everything an active snippet placeholder would act on.
    pub(crate) fn swallow_snippet(&self) {
        self.retain(|event| {
            !matches!(
                event,
                Event::Key { .. }
                    | Event::Text(_)
                    | Event::Paste(_)
                    | Event::Cut
                    | Event::Copy
                    | Event::Ime(_)
            )
        });
    }

    /// Drop the keys and text a non-editable page cannot take, answering whether any arrived.
    pub(crate) fn swallow_read_only_typing(&self) -> bool {
        let before = self.events.borrow().len();
        self.retain(|event| {
            let typed = match event {
                Event::Text(text) => !text.is_empty(),
                Event::Paste(_) | Event::Cut => true,
                Event::Key { key, .. } => {
                    matches!(key, Key::Backspace | Key::Delete | Key::Enter | Key::Tab)
                }
                _ => false,
            };
            !typed
        });
        self.events.borrow().len() != before
    }

    /// Drop the cut event Helix insert mode sends as its completion chord.
    pub(crate) fn drop_cut(&self) {
        self.retain(|event| !matches!(event, Event::Cut));
    }

    /// Drop every press of `key`, whatever chord it was part of.
    pub(crate) fn drop_pressed_key(&self, key: impl Into<crate::configure::input::Key>) {
        let key: Key = key.into().into();
        self.retain(|event| {
            !matches!(event, Event::Key { key: pressed, pressed: true, .. } if *pressed == key)
        });
    }

    /// Consume one key chord the language layer claimed, as egui's `consume_key` would.
    pub(crate) fn consume(&self, key: impl Into<crate::configure::input::Key>) {
        let key: Key = key.into().into();
        let modifiers = self.ctx.input(|input| input.modifiers);
        self.events.borrow_mut().retain(|event| !claimed_press(event, modifiers, key));
        self.ctx.input_mut(|input| {
            input.consume_key(modifiers, key);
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
        let modifiers: Modifiers = modifiers.into().into();
        let key: Key = key.into().into();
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
            !claimed_press(event, modifiers, key)
                && !matches!(event, Event::Text(text) if typed.as_deref() == Some(text.as_str()))
        });
        true
    }

    /// Drop the events `keep` refuses from both the context and the retained snapshot.
    ///
    /// `keep` runs once per retained-snapshot event, so a layer that collects what it consumed
    /// while filtering cannot collect the same event twice; the context then drops exactly the
    /// events that were refused there.
    pub(crate) fn retain(&self, mut keep: impl FnMut(&Event) -> bool) {
        let mut refused: Vec<Event> = Vec::new();
        {
            let mut events = self.events.borrow_mut();
            events.retain(|event| {
                let kept = keep(event);
                if !kept {
                    refused.push(event.clone());
                }
                kept
            });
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
fn claimed_press(event: &Event, modifiers: Modifiers, key: Key) -> bool {
    matches!(
        event,
        Event::Key { key: pressed, modifiers: event_modifiers, pressed: true, .. }
            if *pressed == key && event_modifiers.matches_logically(modifiers)
    )
}
