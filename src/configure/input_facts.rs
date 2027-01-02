//! Per-frame input facts, captured once and shared by every key layer.
//!
//! The events and focus state for a frame are read here only. Key consumers decide from these
//! facts what a keystroke means and record which events they consumed; the consuming layer
//! applies that decision to the frontend's queue before the next layer runs, and the retained
//! snapshot follows it, so no layer has to re-read the raw events to know whether a key is still
//! available.
//!
//! The snapshot itself is toolkit-neutral (`configure::input::InputSnapshot`); `capture` takes
//! CPUI's per-frame `Input`, the only frontend silens has.

use std::cell::RefCell;
use std::marker::PhantomData;

use crate::configure::input::{
    CpuiInputCapture, InputEvent, InputSnapshot, Modifiers, Point, Vector,
};

#[path = "input_facts_claims.rs"]
mod claims;
#[cfg(test)]
#[path = "input_facts_tests.rs"]
mod tests;

thread_local! {
    /// Pointer travel and click streaks that outlive one CPUI frame.
    static CAPTURE: RefCell<CpuiInputCapture> = RefCell::new(CpuiInputCapture::default());
}

/// What the input devices and focus state reported for one frame.
pub(crate) struct InputFacts<'a> {
    state: RefCell<InputSnapshot>,
    copied: RefCell<Vec<String>>,
    /// The facts borrow nothing from the frame; the lifetime keeps callers' signatures stable.
    source: PhantomData<&'a ()>,
}

impl<'a> InputFacts<'a> {
    /// Capture one CPUI frame's input as the shared facts.
    pub(crate) fn capture(input: &'a cpui::Input) -> Self {
        let snapshot = CAPTURE.with(|capture| capture.borrow_mut().capture(input));
        Self {
            state: RefCell::new(snapshot),
            copied: RefCell::new(Vec::new()),
            source: PhantomData,
        }
    }

    /// Take a frame's facts as a frontend reported them, with no toolkit context behind them.
    ///
    /// Claims only move the retained snapshot and collect copied text; the caller drains that
    /// text with [`Self::take_copied_text`] and forwards it to its own clipboard.
    pub(crate) fn from_snapshot(snapshot: InputSnapshot) -> InputFacts<'static> {
        InputFacts {
            state: RefCell::new(snapshot),
            copied: RefCell::new(Vec::new()),
            source: PhantomData,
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
    pub(crate) fn take_copied_text(&self) -> Vec<String> {
        std::mem::take(&mut self.copied.borrow_mut())
    }
}
