//! UI-neutral input vocabulary shared by the configuration grammar and the frontends.
//!
//! The grammar names keys and modifier chords on its own; only the frontend adapters translate
//! between these types and a toolkit's own event model.

mod cpui_bridge;
mod event;
mod geometry;
mod key;
mod modifiers;
mod snapshot;

pub(crate) use cpui_bridge::CpuiInputCapture;
pub(crate) use event::{InputEvent, MouseWheelUnit, PointerButton};
pub(crate) use geometry::{Point, Vector};
pub(crate) use key::Key;
pub(crate) use modifiers::Modifiers;
pub(crate) use snapshot::InputSnapshot;
