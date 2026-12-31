//! Per-frame input facts, captured once and shared by every key layer.
//!
//! The raw `egui::Event`s and focus state for a frame are read here only. Key consumers decide
//! from these facts what a keystroke means and record which events they consumed; the consuming
//! layer applies that decision to the context before the next layer runs, so no layer has to
//! re-read the raw events to know whether a key is still available.

use egui::{Context, Event, ImeEvent, Key, Modifiers, Pos2};

/// What the input devices and focus state reported for one frame.
pub(crate) struct InputFacts<'a> {
    ctx: &'a Context,
    events: Vec<Event>,
    modifiers: Modifiers,
    pointer_pressed: bool,
    pointer_hover: Option<Pos2>,
    text_edit_focused: bool,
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
            events,
            modifiers,
            pointer_pressed,
            pointer_hover,
            text_edit_focused: ctx.text_edit_focused(),
        }
    }

    pub(crate) fn events(&self) -> &[Event] {
        &self.events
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

    /// Whether a key press arrived this frame, matching egui's `key_pressed`.
    pub(crate) fn pressed(&self, key: Key) -> bool {
        self.events.iter().any(|event| {
            matches!(event, Event::Key { key: pressed_key, pressed: true, .. } if *pressed_key == key)
        })
    }

    pub(crate) fn any_event(&self, matches: impl FnMut(&Event) -> bool) -> bool {
        self.events.iter().any(matches)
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

    /// Drop the cut event Helix insert mode sends as its completion chord.
    pub(crate) fn drop_cut(&self) {
        self.retain(|event| !matches!(event, Event::Cut));
    }

    /// Consume one key chord the language layer claimed, as egui's `consume_key` would.
    pub(crate) fn consume(&self, key: Key) {
        self.ctx.input_mut(|input| {
            let modifiers = input.modifiers;
            input.consume_key(modifiers, key);
        });
    }

    fn retain(&self, keep: impl FnMut(&Event) -> bool) {
        self.ctx.input_mut(|input| input.events.retain(keep));
    }
}

#[cfg(test)]
#[path = "input_facts_tests.rs"]
mod tests;
