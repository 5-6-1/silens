//! The toolkit-neutral facts one frame reports, before any layer claims events.

use super::geometry::{Point, Vector};
use super::{InputEvent, Modifiers};

/// Everything the input layers may ask about a frame, in neutral terms.
///
/// A frontend fills this from its own input state and hands it to
/// `InputFacts::from_snapshot`; the CPUI capture path builds the same shape from `cpui::Input`.
#[derive(Clone, Debug, Default)]
pub(crate) struct InputSnapshot {
    /// The frame's events in neutral form, in the order the frontend reported them.
    pub(crate) events: Vec<InputEvent>,
    /// Which modifier keys are held.
    pub(crate) modifiers: Modifiers,
    /// Whether any pointer button went down this frame.
    pub(crate) pointer_pressed: bool,
    /// Where the pointer hovers, when it is over the window.
    pub(crate) pointer_hover: Option<Point>,
    /// Whether a click landed on any button this frame.
    pub(crate) pointer_any_click: bool,
    /// Whether the primary pointer button went down this frame.
    pub(crate) pointer_primary_pressed: bool,
    /// Whether the primary pointer button is held down.
    pub(crate) pointer_primary_down: bool,
    /// Whether the primary pointer button was released this frame.
    pub(crate) pointer_primary_released: bool,
    /// Whether the primary pointer button was double-clicked this frame.
    pub(crate) pointer_double_click: bool,
    /// Whether the primary pointer button was triple-clicked this frame.
    pub(crate) pointer_triple_click: bool,
    /// Where the pointer button went down, when a press is in flight.
    pub(crate) pointer_press_origin: Option<Point>,
    /// Whether any pointer button was released this frame.
    pub(crate) pointer_any_released: bool,
    /// Where the pointer interacted this frame, when it did.
    pub(crate) pointer_interact: Option<Point>,
    /// Where the pointer was last seen.
    pub(crate) pointer_latest: Option<Point>,
    /// How far the pointer moved since the last frame.
    pub(crate) pointer_delta: Vector,
    /// Whether any pointer button is held down.
    pub(crate) pointer_any_down: bool,
    /// The wheel's smooth scroll for this frame.
    pub(crate) scroll_delta: Vector,
    /// The frame's wall-clock time.
    pub(crate) time: f64,
    /// The stable frame delta.
    pub(crate) stable_dt: f32,
    /// Whether the window holds keyboard focus.
    pub(crate) focused: bool,
    /// The largest texture side the renderer accepts.
    pub(crate) max_texture_side: f32,
    /// The viewport's inner size.
    pub(crate) viewport_size: Vector,
    /// Whether the frontend reports a focused text input.
    pub(crate) text_edit_focused: bool,
    /// Whether a widget on the frontend currently claims keyboard input.
    pub(crate) wants_keyboard: bool,
}
