//! Per-frame input facts, captured once and shared by every key layer.
//!
//! The raw `egui::Event`s and focus state for a frame are read here only. Key consumers decide
//! from these facts what a keystroke means and record which events they consumed; the consuming
//! layer applies that decision to the context before the next layer runs, and the retained
//! snapshot follows it, so no layer has to re-read the raw events to know whether a key is still
//! available.

use std::cell::RefCell;

use egui::{Context, Event, ImeEvent, Key, Modifiers, Pos2};

/// What the input devices and focus state reported for one frame.
pub(crate) struct InputFacts<'a> {
    ctx: &'a Context,
    events: RefCell<Vec<Event>>,
    modifiers: Modifiers,
    pointer_pressed: bool,
    pointer_hover: Option<Pos2>,
    text_edit_focused: bool,
    wants_keyboard: bool,
}

impl<'a> InputFacts<'a> {
    pub(crate) fn capture(ctx: &'a Context) -> Self {
        let (events, modifiers, pointer_pressed, pointer_hover) = ctx.input(|input| {
            (
                input.events.clone(),
                input.modifiers,
                input.pointer.any_pressed(),
                input.pointer.hover_pos(),
            )
        });
        Self {
            ctx,
            events: RefCell::new(events),
            modifiers,
            pointer_pressed,
            pointer_hover,
            text_edit_focused: ctx.text_edit_focused(),
            wants_keyboard: ctx.egui_wants_keyboard_input(),
        }
    }

    /// The events still up for grabs, after every earlier layer's claims.
    pub(crate) fn events(&self) -> std::cell::Ref<'_, Vec<Event>> {
        self.events.borrow()
    }

    pub(crate) fn modifiers(&self) -> Modifiers {
        self.modifiers
    }

    pub(crate) fn pointer_pressed(&self) -> bool {
        self.pointer_pressed
    }

    pub(crate) fn pointer_hover(&self) -> Option<Pos2> {
        self.pointer_hover
    }

    pub(crate) fn text_edit_focused(&self) -> bool {
        self.text_edit_focused
    }

    /// Whether any egui widget holds keyboard focus, matching egui's own predicate.
    pub(crate) fn wants_keyboard(&self) -> bool {
        self.wants_keyboard
    }

    /// Whether a key press arrived this frame, matching egui's `key_pressed`.
    pub(crate) fn pressed(&self, key: Key) -> bool {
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
    pub(crate) fn drop_pressed_key(&self, key: Key) {
        self.retain(|event| {
            !matches!(event, Event::Key { key: pressed, pressed: true, .. } if *pressed == key)
        });
    }

    /// Consume one key chord the language layer claimed, as egui's `consume_key` would.
    pub(crate) fn consume(&self, key: Key) {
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
    pub(crate) fn consume_chord(&self, modifiers: Modifiers, key: Key) -> bool {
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
    pub(crate) fn retain(&self, keep: impl Fn(&Event) -> bool) {
        self.events.borrow_mut().retain(|event| keep(event));
        self.ctx.input_mut(|input| input.events.retain(|event| keep(event)));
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

#[cfg(test)]
#[path = "input_facts_tests.rs"]
mod tests;
