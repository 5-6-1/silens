//! Toolkit-neutral geometry for the per-frame input snapshot.
//!
//! Positions and displacements are simple points in window coordinates; a frontend adapter
//! converts its own geometry type to these when it reports a frame.

/// A position in window coordinates, measured in points.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Point {
    pub x: f32,
    pub y: f32,
}

/// A displacement or size in points.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Vector {
    pub x: f32,
    pub y: f32,
}

impl Vector {
    pub(crate) const ZERO: Self = Self { x: 0.0, y: 0.0 };
}
