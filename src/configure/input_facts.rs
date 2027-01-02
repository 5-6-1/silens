//! Per-frame input facts, captured once and shared by every key layer.
//!
//! The events and focus state for a frame are read here only. Key consumers decide from these
//! facts what a keystroke means and record which events they consumed; the consuming layer
//! applies that decision to the frontend's queue before the next layer runs, and the retained
//! snapshot follows it, so no layer has to re-read the raw events to know whether a key is still
//! available.

use std::cell::RefCell;

use egui::{Context, Event, Modifiers, Pos2, Vec2};

use crate::configure::input::InputEvent;

/// What the input devices and focus state reported for one frame.
pub(crate) struct InputFacts<'a> {
    ctx: &'a Context,
    events: RefCell<Vec<InputEvent>>,
    source_events: RefCell<Vec<Event>>,
    modifiers: Modifiers,
    pointer_pressed: bool,
    pointer_hover: Option<Pos2>,
    pointer_any_click: bool,
    pointer_primary_pressed: bool,
    pointer_primary_down: bool,
    pointer_primary_released: bool,
    pointer_double_click: bool,
    pointer_triple_click: bool,
    pointer_press_origin: Option<Pos2>,
    pointer_any_released: bool,
    pointer_interact: Option<Pos2>,
    pointer_latest: Option<Pos2>,
    pointer_delta: Vec2,
    pointer_any_down: bool,
    scroll_delta: Vec2,
    time: f64,
    stable_dt: f32,
    focused: bool,
    max_texture_side: f32,
    viewport_size: Vec2,
    text_edit_focused: bool,
    wants_keyboard: bool,
}

impl<'a> InputFacts<'a> {
    pub(crate) fn capture(ctx: &'a Context) -> Self {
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
                input.viewport().inner_rect.map_or(Vec2::ZERO, |rect| rect.size()),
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
        Self {
            ctx,
            events: RefCell::new(events),
            source_events: RefCell::new(source_events),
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
            text_edit_focused: ctx.text_edit_focused(),
            wants_keyboard: ctx.egui_wants_keyboard_input(),
        }
    }

    /// The events still up for grabs, after every earlier layer's claims.
    pub(crate) fn events(&self) -> std::cell::Ref<'_, Vec<InputEvent>> {
        self.events.borrow()
    }

    /// The modifier state of this frame as UI-neutral flags.
    pub(crate) fn modifiers(&self) -> crate::configure::input::Modifiers {
        self.modifiers.into()
    }

    pub(crate) fn pointer_pressed(&self) -> bool {
        self.pointer_pressed
    }

    pub(crate) fn pointer_hover(&self) -> Option<Pos2> {
        self.pointer_hover
    }

    /// Whether a click landed on any button this frame.
    pub(crate) fn pointer_any_click(&self) -> bool {
        self.pointer_any_click
    }

    /// Whether the primary pointer button went down this frame.
    pub(crate) fn pointer_primary_pressed(&self) -> bool {
        self.pointer_primary_pressed
    }

    /// Whether the primary pointer button is held down.
    pub(crate) fn pointer_primary_down(&self) -> bool {
        self.pointer_primary_down
    }

    /// Whether the primary pointer button was released this frame.
    pub(crate) fn pointer_primary_released(&self) -> bool {
        self.pointer_primary_released
    }

    /// Whether the primary pointer button was double-clicked this frame.
    pub(crate) fn pointer_double_click(&self) -> bool {
        self.pointer_double_click
    }

    /// Whether the primary pointer button was triple-clicked this frame.
    pub(crate) fn pointer_triple_click(&self) -> bool {
        self.pointer_triple_click
    }

    /// Where the pointer button went down, when a press is in flight.
    pub(crate) fn pointer_press_origin(&self) -> Option<Pos2> {
        self.pointer_press_origin
    }

    /// Whether any pointer button was released this frame.
    pub(crate) fn pointer_any_released(&self) -> bool {
        self.pointer_any_released
    }

    /// Where the pointer interacted this frame, when it did.
    pub(crate) fn pointer_interact_pos(&self) -> Option<Pos2> {
        self.pointer_interact
    }

    /// Where the pointer was last seen.
    pub(crate) fn pointer_latest_pos(&self) -> Option<Pos2> {
        self.pointer_latest
    }

    /// How far the pointer moved since the last frame.
    pub(crate) fn pointer_delta(&self) -> Vec2 {
        self.pointer_delta
    }

    /// Whether any pointer button is held down.
    pub(crate) fn pointer_any_down(&self) -> bool {
        self.pointer_any_down
    }

    /// The wheel's smooth scroll for this frame.
    pub(crate) fn scroll_delta(&self) -> Vec2 {
        self.scroll_delta
    }

    /// The frame's wall-clock time.
    pub(crate) fn time(&self) -> f64 {
        self.time
    }

    /// The stable frame delta, clamped by egui.
    pub(crate) fn stable_dt(&self) -> f32 {
        self.stable_dt
    }

    /// Whether the window holds keyboard focus.
    pub(crate) fn focused(&self) -> bool {
        self.focused
    }

    /// The largest texture side this renderer accepts.
    pub(crate) fn max_texture_side(&self) -> f32 {
        self.max_texture_side
    }

    /// The viewport's inner size, when it reported one.
    pub(crate) fn viewport_size(&self) -> Vec2 {
        self.viewport_size
    }

    pub(crate) fn text_edit_focused(&self) -> bool {
        self.text_edit_focused
    }

    /// Whether any egui widget holds keyboard focus, matching egui's own predicate.
    pub(crate) fn wants_keyboard(&self) -> bool {
        self.wants_keyboard
    }
}

#[path = "input_facts_claims.rs"]
mod claims;

#[cfg(test)]
#[path = "input_facts_tests.rs"]
mod tests;
