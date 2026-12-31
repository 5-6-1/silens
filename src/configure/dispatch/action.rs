//! The two words a configuration and the shell share about scale, and the change a handler
//! answers with.
//!
//! They live apart from the trait so `configure::Action` still names the same type everywhere
//! while `mod.rs` stays inside the 350-line budget.

use super::ParameterValue;

/// Which way a zoom goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zoom {
    In,
    Out,
    Reset,
}

/// An action that only a configuration can interpret.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Scale the text, in either direction, or back to 100%.
    Zoom(Zoom),
}

/// A parameter change a configuration decided on.
#[derive(Clone, Debug)]
pub struct ParamChange {
    pub key: &'static str,
    pub value: ParameterValue,
}
