//! Input events the editing layers interpret, independent of the frontend that delivered them.

use super::{Key, Modifiers};

/// One event from the frame's input queue, reduced to what the editing layers understand.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum InputEvent {
    Key { key: Key, pressed: bool, modifiers: Modifiers },
    Text(String),
    Paste(String),
    Copy,
    Cut,
    ImePreedit(String),
    ImeCommit(String),
    PointerButton { button: PointerButton, pressed: bool, modifiers: Modifiers },
    MouseWheel { unit: MouseWheelUnit, delta_x: f32, delta_y: f32 },
}

/// A pointer button the editing layers distinguish.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PointerButton {
    Primary,
    Secondary,
    Middle,
    Extra1,
    Extra2,
}

/// How a mouse wheel delta is measured.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MouseWheelUnit {
    Line,
    Point,
    Page,
}
