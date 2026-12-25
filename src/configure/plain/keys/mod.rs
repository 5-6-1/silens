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
#[path = "core/helix.rs"]
pub(crate) mod helix;
#[path = "editing/helix_apply.rs"]
pub(crate) mod helix_apply;
#[path = "chords/helix_burst.rs"]
pub(crate) mod helix_burst;
#[path = "core/helix_centre.rs"]
pub(crate) mod helix_centre;
#[path = "chords/helix_chords.rs"]
pub(crate) mod helix_chords;
#[path = "chords/helix_command.rs"]
pub(crate) mod helix_command;
#[path = "chords/helix_command_run.rs"]
pub(crate) mod helix_command_run;
#[path = "editing/helix_comment.rs"]
pub(crate) mod helix_comment;
#[path = "navigation/helix_fold.rs"]
pub(crate) mod helix_fold;
#[path = "core/helix_gate.rs"]
pub(crate) mod helix_gate;
#[path = "editing/helix_indent.rs"]
pub(crate) mod helix_indent;
#[path = "editing/helix_insert.rs"]
pub(crate) mod helix_insert;
#[path = "editing/helix_insert_keys.rs"]
pub(crate) mod helix_insert_keys;
#[path = "navigation/helix_jump.rs"]
pub(crate) mod helix_jump;
#[path = "targets/helix_label.rs"]
pub(crate) mod helix_label;
#[path = "targets/helix_lines.rs"]
pub(crate) mod helix_lines;
#[path = "chords/helix_macro.rs"]
pub(crate) mod helix_macro;
#[path = "text/helix_match.rs"]
pub(crate) mod helix_match;
#[path = "interface/helix_menu.rs"]
pub(crate) mod helix_menu;
#[path = "interface/helix_menu_keys.rs"]
pub(crate) mod helix_menu_keys;
#[path = "core/helix_motion.rs"]
pub(crate) mod helix_motion;
#[path = "interface/helix_multi.rs"]
pub(crate) mod helix_multi;
#[path = "navigation/helix_number.rs"]
pub(crate) mod helix_number;
#[path = "navigation/helix_page.rs"]
pub(crate) mod helix_page;
#[path = "text/helix_pairs.rs"]
pub(crate) mod helix_pairs;
#[path = "core/helix_pending.rs"]
pub(crate) mod helix_pending;
#[path = "interface/helix_picker.rs"]
pub(crate) mod helix_picker;
#[path = "text/helix_regex.rs"]
pub(crate) mod helix_regex;
#[path = "interface/helix_register.rs"]
pub(crate) mod helix_register;
#[path = "chords/helix_repeat.rs"]
pub(crate) mod helix_repeat;
#[path = "core/helix_run.rs"]
pub(crate) mod helix_run;
#[path = "chords/helix_run_chords.rs"]
mod helix_run_chords;
#[path = "text/helix_search.rs"]
pub(crate) mod helix_search;
#[path = "navigation/helix_select.rs"]
pub(crate) mod helix_select;
#[path = "editing/helix_shape.rs"]
pub(crate) mod helix_shape;
#[path = "interface/helix_space.rs"]
pub(crate) mod helix_space;
#[path = "core/helix_state.rs"]
pub(crate) mod helix_state;
#[path = "core/helix_step.rs"]
pub(crate) mod helix_step;
#[path = "editing/helix_surround.rs"]
pub(crate) mod helix_surround;
#[path = "navigation/helix_tabs.rs"]
pub(crate) mod helix_tabs;
#[path = "editing/helix_trim.rs"]
pub(crate) mod helix_trim;
#[path = "text/helix_word.rs"]
pub(crate) mod helix_word;
#[path = "interface/multi.rs"]
pub(crate) mod multi;

// The model is `helix::helix`; callers say `crate::app::helix_state` through the re-export in
// `src/app/mod.rs`, so this directory does not need to hand its own names out again.
