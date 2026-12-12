//! Helix mode: the model (`helix`), the steps it produces, and the modules that carry them out.
//!
//! This is the plain text configuration's keyboard, so it lives with that configuration. A file
//! here still says `super::doc` and `super::viewer`, which is why the group imports the app's names
//! below; the plain group re-exports these modules so the rest of the crate keeps saying
//! `crate::configure::plain::keys::…`.
//!
//! The files ending in `_tests.rs` are not declared here: each one is a `#[path]` child of the
//! module it tests, which is why it travels with that module.

/// The rest of the crate's names, so a file here keeps saying `super::doc` and `super::viewer`.
///
/// The body, the input gate and the key table all use the same library of text drawing; this glob
/// is what makes the move a move instead of a rewrite of every path inside it.
use crate::app::*;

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
pub(crate) mod helix_fold;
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
pub(crate) mod helix_menu_keys;
pub(crate) mod helix_motion;
pub(crate) mod helix_multi;
pub(crate) mod helix_number;
pub(crate) mod helix_page;
pub(crate) mod helix_pairs;
pub(crate) mod helix_pending;
pub(crate) mod helix_picker;
pub(crate) mod helix_regex;
pub(crate) mod helix_register;
pub(crate) mod helix_repeat;
pub(crate) mod helix_run;
mod helix_run_chords;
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
pub(crate) mod multi;

// The model is `helix::helix`; callers say `crate::app::helix_state` through the re-export in
// `src/app/mod.rs`, so this directory does not need to hand its own names out again.
