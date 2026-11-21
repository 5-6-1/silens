//! Helix mode: the model (`helix`), the steps it produces, and the modules that carry them out.
//!
//! The group re-exports its parent so a file here keeps saying `super::doc` and `super::viewer`, and
//! the parent re-exports the group so the rest of the crate keeps saying `crate::app::helix_state`.
//! That is what lets files move into a tree without rewriting every path around them.
//!
//! The files ending in `_tests.rs` are not declared here: each one is a `#[path]` child of the
//! module it tests, which is why it travels with that module.

/// The parent's names, so a file here keeps saying `super::doc` and `super::viewer`.
///
/// This import is private on purpose: the group declares its own modules, and the parent
/// re-exports those. Re-exporting this glob too would hand the parent its own names twice.
use super::*;

/// The model keeps the name the group has: `helix::helix` reads as "the helix model", and every
/// caller already says `app::helix::Mode`.
#[allow(clippy::module_inception)]
pub(crate) mod helix;
pub(crate) mod helix_apply;
pub(crate) mod helix_burst;
pub(crate) mod helix_centre;
pub(crate) mod helix_chords;
pub(crate) mod helix_command;
pub(crate) mod helix_command_run;
pub(crate) mod helix_comment;
pub(crate) mod helix_gate;
pub(crate) mod helix_indent;
pub(crate) mod helix_insert;
pub(crate) mod helix_insert_keys;
pub(crate) mod helix_jump;
pub(crate) mod helix_label;
pub(crate) mod helix_lines;
pub(crate) mod helix_macro;
pub(crate) mod helix_match;
pub(crate) mod helix_menu;
pub(crate) mod helix_motion;
pub(crate) mod helix_multi;
pub(crate) mod helix_number;
pub(crate) mod helix_page;
pub(crate) mod helix_pairs;
pub(crate) mod helix_picker;
pub(crate) mod helix_regex;
pub(crate) mod helix_register;
pub(crate) mod helix_repeat;
pub(crate) mod helix_run;
pub(crate) mod helix_search;
pub(crate) mod helix_select;
pub(crate) mod helix_shape;
pub(crate) mod helix_space;
pub(crate) mod helix_state;
pub(crate) mod helix_step;
pub(crate) mod helix_surround;
pub(crate) mod helix_tabs;
pub(crate) mod helix_trim;
pub(crate) mod helix_word;

/// `app::helix` used to be the file `helix.rs`, so `crate::app::helix::Mode` must keep working now
/// that the name belongs to this directory.
pub(crate) use self::helix::*;
