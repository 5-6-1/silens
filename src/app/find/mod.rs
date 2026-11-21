//! Finding: the search state, its matchers, and the mapping between bytes and characters.
//!
//! The group re-exports its parent so a file here keeps saying `super::doc`, and the parent
//! re-exports the group so the rest of the crate keeps its old names (`crate::app::find`).

/// The parent's names, so a file here keeps the paths it was moved with.
use super::*;

/// The search state keeps the name the group has: `find::find` is "the find state".
#[allow(clippy::module_inception)]
pub(crate) mod find;
pub(crate) mod find_regex;
pub(crate) mod find_scan;
pub(crate) mod find_state;
pub(crate) mod mapped;
pub(crate) mod mapping;
pub(crate) mod matcher;
