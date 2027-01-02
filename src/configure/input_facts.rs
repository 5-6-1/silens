//! Per-frame input facts, captured once and shared by every key layer.
//!
//! The events and focus state for a frame are read here only. Key consumers decide from these
//! facts what a keystroke means and record which events they consumed; the consuming layer
//! applies that decision to the frontend's queue before the next layer runs, and the retained
//! snapshot follows it, so no layer has to re-read the raw events to know whether a key is still
//! available.
//!
//! The snapshot itself is toolkit-neutral (`configure::input::InputSnapshot`); only the egui
//! adapter behind `capture` knows about a context.

use std::cell::RefCell;

use crate::configure::input::{InputEvent, InputSnapshot, Modifiers, Point, Vector};

#[path = "input_facts_backend.rs"]
mod backend;
#[path = "input_facts_claims.rs"]
mod claims;
#[cfg(test)]
#[path = "input_facts_tests.rs"]
mod tests;

use backend::Backend;

/// What the input devices and focus state reported for one frame.
pub(crate) struct InputFacts<'a> {
    state: RefCell<InputSnapshot>,
    backend: Backend<'a>,
    copied: RefCell<Vec<String>>,
}

impl<'a> InputFacts<'a> {
    /// Capture one egui frame's facts, keeping egui's raw queue behind every claim.
    pub(crate) fn capture(ctx: &'a egui::Context) -> Self {
        let (
            raw_events,
            modifiers,
            pointer_pressed,
            pointer_hover,
            pointer_any_click,
            pointer_primary_pressed,
            pointer_primary_down,
            pointer_primary_released,
            pointer_double_click,
            pointer_triple_click,
            pointer_press_origin,
            pointer_any_released,
            pointer_interact,
            pointer_latest,
            pointer_delta,
            pointer_any_down,
            scroll_delta,
            time,
            stable_dt,
            focused,
            max_texture_side,
            viewport_size,
        ) = ctx.input(|input| {
            (
                input.events.clone(),
                input.modifiers,
                input.pointer.any_pressed(),
                input.pointer.hover_pos(),
                input.pointer.any_click(),
                input.pointer.primary_pressed(),
                input.pointer.primary_down(),
                input.pointer.button_released(egui::PointerButton::Primary),
                input.pointer.button_double_clicked(egui::PointerButton::Primary),
                input.pointer.button_triple_clicked(egui::PointerButton::Primary),
                input.pointer.press_origin(),
                input.pointer.any_released(),
                input.pointer.interact_pos(),
                input.pointer.latest_pos(),
                input.pointer.delta(),
                input.pointer.any_down(),
                input.smooth_scroll_delta,
                input.time,
                input.stable_dt,
                input.focused,
                input.max_texture_side as f32,
                input.viewport().inner_rect.map_or(egui::Vec2::ZERO, |rect| rect.size()),
            )
        });
        let mut events = Vec::with_capacity(raw_events.len());
        let mut source_events = Vec::with_capacity(raw_events.len());
        for event in raw_events {
            if let Some(neutral) = InputEvent::from_egui(&event) {
                events.push(neutral);
                source_events.push(event);
            }
        }
        let snapshot = InputSnapshot {
            events,
            modifiers: modifiers.into(),
            pointer_pressed,
            pointer_hover: pointer_hover.map(Into::into),
            pointer_any_click,
            pointer_primary_pressed,
            pointer_primary_down,
            pointer_primary_released,
            pointer_double_click,
            pointer_triple_click,
            pointer_press_origin: pointer_press_origin.map(Into::into),
            pointer_any_released,
            pointer_interact: pointer_interact.map(Into::into),
            pointer_latest: pointer_latest.map(Into::into),
            pointer_delta: pointer_delta.into(),
            pointer_any_down,
            scroll_delta: scroll_delta.into(),
            time,
            stable_dt,
            focused,
            max_texture_side,
            viewport_size: viewport_size.into(),
            text_edit_focused: ctx.text_edit_focused(),
            wants_keyboard: ctx.egui_wants_keyboard_input(),
        };
        Self {
            state: RefCell::new(snapshot),
            backend: Backend::Egui { ctx, source_events: RefCell::new(source_events) },
            copied: RefCell::new(Vec::new()),
        }
    }

    /// Take a frame's facts as a frontend reported them, with no toolkit context behind them.
    ///
    /// Claims only move the retained snapshot and collect copied text; the caller drains that
    /// text with [`Self::take_copied_text`] and forwards it to its own clipboard.
    #[allow(dead_code, reason = "the CPUI frontend captures its frames through this entry point")]
    pub(crate) fn from_snapshot(snapshot: InputSnapshot) -> InputFacts<'static> {
        InputFacts {
            state: RefCell::new(snapshot),
            backend: Backend::Neutral,
            copied: RefCell::new(Vec::new()),
        }
    }

    /// The events still up for grabs, after every earlier layer's claims.
    pub(crate) fn events(&self) -> std::cell::Ref<'_, Vec<InputEvent>> {
        std::cell::Ref::map(self.state.borrow(), |state| &state.events)
    }

    /// The modifier state of this frame as UI-neutral flags.
    pub(crate) fn modifiers(&self) -> Modifiers {
        self.state.borrow().modifiers
    }

    pub(crate) fn pointer_pressed(&self) -> bool {
        self.state.borrow().pointer_pressed
    }

    pub(crate) fn pointer_hover(&self) -> Option<Point> {
        self.state.borrow().pointer_hover
    }

    /// Whether a click landed on any button this frame.
    pub(crate) fn pointer_any_click(&self) -> bool {
        self.state.borrow().pointer_any_click
    }

    /// Whether the primary pointer button went down this frame.
    pub(crate) fn pointer_primary_pressed(&self) -> bool {
        self.state.borrow().pointer_primary_pressed
    }

    /// Whether the primary pointer button is held down.
    pub(crate) fn pointer_primary_down(&self) -> bool {
        self.state.borrow().pointer_primary_down
    }

    /// Whether the primary pointer button was released this frame.
    pub(crate) fn pointer_primary_released(&self) -> bool {
        self.state.borrow().pointer_primary_released
    }

    /// Whether the primary pointer button was double-clicked this frame.
    pub(crate) fn pointer_double_click(&self) -> bool {
        self.state.borrow().pointer_double_click
    }

    /// Whether the primary pointer button was triple-clicked this frame.
    pub(crate) fn pointer_triple_click(&self) -> bool {
        self.state.borrow().pointer_triple_click
    }

    /// Where the pointer button went down, when a press is in flight.
    pub(crate) fn pointer_press_origin(&self) -> Option<Point> {
        self.state.borrow().pointer_press_origin
    }

    /// Whether any pointer button was released this frame.
    pub(crate) fn pointer_any_released(&self) -> bool {
        self.state.borrow().pointer_any_released
    }

    /// Where the pointer interacted this frame, when it did.
    pub(crate) fn pointer_interact_pos(&self) -> Option<Point> {
        self.state.borrow().pointer_interact
    }

    /// Where the pointer was last seen.
    pub(crate) fn pointer_latest_pos(&self) -> Option<Point> {
        self.state.borrow().pointer_latest
    }

    /// How far the pointer moved since the last frame.
    pub(crate) fn pointer_delta(&self) -> Vector {
        self.state.borrow().pointer_delta
    }

    /// Whether any pointer button is held down.
    pub(crate) fn pointer_any_down(&self) -> bool {
        self.state.borrow().pointer_any_down
    }

    /// The wheel's smooth scroll for this frame.
    pub(crate) fn scroll_delta(&self) -> Vector {
        self.state.borrow().scroll_delta
    }

    /// The frame's wall-clock time.
    pub(crate) fn time(&self) -> f64 {
        self.state.borrow().time
    }

    /// The stable frame delta.
    pub(crate) fn stable_dt(&self) -> f32 {
        self.state.borrow().stable_dt
    }

    /// Whether the window holds keyboard focus.
    pub(crate) fn focused(&self) -> bool {
        self.state.borrow().focused
    }

    /// The largest texture side this renderer accepts.
    pub(crate) fn max_texture_side(&self) -> f32 {
        self.state.borrow().max_texture_side
    }

    /// The viewport's inner size, when it reported one.
    pub(crate) fn viewport_size(&self) -> Vector {
        self.state.borrow().viewport_size
    }

    /// Whether the frontend reports a focused text input.
    pub(crate) fn text_edit_focused(&self) -> bool {
        self.state.borrow().text_edit_focused
    }

    /// Whether a widget on the frontend currently claims keyboard input.
    pub(crate) fn wants_keyboard(&self) -> bool {
        self.state.borrow().wants_keyboard
    }

    /// Take the clipboard text a neutral frontend collected from claims this frame.
    #[allow(dead_code, reason = "the CPUI frontend drains copied text into its own clipboard")]
    pub(crate) fn take_copied_text(&self) -> Vec<String> {
        std::mem::take(&mut self.copied.borrow_mut())
    }
}
