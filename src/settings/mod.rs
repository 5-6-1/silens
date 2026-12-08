//! Settings: what the file says, how it is parsed, and the setup that applies it.
//!
//! `crate::settings` used to be the file `settings.rs`, so the group re-exports it and everything
//! that said `crate::settings::Settings` keeps working.

pub(crate) mod settings_body;
pub(crate) mod settings_keys;
pub(crate) mod settings_typography;

/// The parsed settings keep the group's name: `settings::settings` is "the settings file".
#[allow(clippy::module_inception)]
pub(crate) mod settings;

/// `crate::settings` used to be the file `settings.rs`, so its names must keep resolving from here.
pub(crate) use self::settings::*;

/// The `tools` line's names, re-exported so `crate::settings::tool_names` keeps working.
pub(crate) use self::settings::{default_tools, tool_names};

/// Why a write was refused, so the command channel can tell "no such key" from "bad value".
pub(crate) use self::settings_keys::Unset;
