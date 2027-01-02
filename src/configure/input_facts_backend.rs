//! The frontend queue behind the shared input facts.
//!
//! egui's context is the only raw queue today; the neutral variant has no toolkit behind it and
//! lets a frontend hand in a snapshot and receive every claim in its own retained copy.

use std::cell::RefCell;

use egui::{Context, Event, Key, Modifiers};

use crate::configure::input::InputEvent;

pub(super) enum Backend<'a> {
    Egui {
        ctx: &'a Context,
        source_events: RefCell<Vec<Event>>,
    },
    #[allow(dead_code, reason = "constructed by InputFacts::from_snapshot for the CPUI frontend")]
    Neutral,
}

impl Backend<'_> {
    /// Consume one formatting chord on the raw queue the way egui's `consume_key` would.
    ///
    /// Returns the typed character that followed the chord, or `None` when egui would not
    /// claim the chord at all.
    pub(super) fn consume_chord(&self, modifiers: Modifiers, key: Key) -> Option<Option<String>> {
        let Self::Egui { ctx, .. } = self else { return None };
        ctx.input_mut(|input| {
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
        })
    }

    /// Consume one key chord on the raw queue.
    pub(super) fn consume_key(&self, modifiers: Modifiers, key: Key) {
        if let Self::Egui { ctx, .. } = self {
            ctx.input_mut(|input| {
                input.consume_key(modifiers, key);
            });
        }
    }

    /// Filter the retained neutral events and their raw source events in step.
    ///
    /// Returns the raw events that were refused, so the caller can drop them from the raw
    /// queue after the neutral snapshot has been updated.
    pub(super) fn retain(
        &self, events: &mut Vec<InputEvent>, keep: &mut dyn FnMut(&InputEvent) -> bool,
    ) -> Vec<Event> {
        match self {
            Self::Egui { source_events, .. } => {
                let mut source = source_events.borrow_mut();
                let mut refused = Vec::new();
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
                refused
            }
            Self::Neutral => {
                let mut kept = Vec::with_capacity(events.len());
                for event in events.drain(..) {
                    if keep(&event) {
                        kept.push(event);
                    }
                }
                *events = kept;
                Vec::new()
            }
        }
    }

    /// Drop the raw events that corresponded to refused neutral events.
    pub(super) fn forget(&self, refused: &[Event]) {
        if refused.is_empty() {
            return;
        }
        if let Self::Egui { ctx, .. } = self {
            ctx.input_mut(|input| {
                for event in refused {
                    if let Some(at) = input.events.iter().position(|kept| kept == event) {
                        input.events.remove(at);
                    }
                }
            });
        }
    }
}
