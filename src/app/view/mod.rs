//! The view: one draw path (`viewer::view`) and everything it measures or paints.
//!
//! The group re-exports its parent so a file here keeps saying `super::doc`, and the parent
//! re-exports the group so the rest of the crate keeps its old names (`crate::app::viewer_metrics`).

/// The parent's names, so a file here keeps the paths it was moved with.
use super::*;

pub(crate) mod binary_body;
pub(crate) mod buffer_seed;
mod host;

// Geometry lives in `crate::geometry`; these names stay so the view's own paths keep reading
// short. A re-export, not a second definition.
pub(crate) use crate::geometry::{coords, rows as geometry};

pub(crate) mod caret_blink;
pub(crate) mod links;
pub(crate) mod places;
pub(crate) mod rainbow;
pub(crate) mod render;
pub(crate) mod row_width;
pub(crate) mod scroll_look;
pub(crate) mod syntax_rows;
pub(crate) mod view_snapshot;
pub(crate) mod viewer;
pub(crate) mod viewer_cache;
pub(crate) mod viewer_caret;
pub(crate) mod viewer_cue_marks;
pub(crate) mod viewer_cue_span;
pub(crate) mod viewer_cues;
pub(crate) mod viewer_debug;
pub(crate) mod viewer_follow;
pub(crate) mod viewer_hit;
pub(crate) mod viewer_ime;
pub(crate) mod viewer_input_frame;
pub(crate) mod viewer_metrics;
pub(crate) mod viewer_mixed;
mod viewer_rows;
mod viewer_rtl;
pub(crate) mod viewer_scroll;
pub(crate) mod viewer_selection;
pub(crate) mod viewer_settings;
pub(crate) mod viewer_wheel;
pub(crate) mod viewer_xscroll;
pub(crate) mod viewport_watch;
pub(crate) mod visual_row;
pub(crate) mod visual_width;
pub(crate) mod window_size;
pub(crate) mod wrap;
pub(crate) mod wrap_hold;
pub(crate) mod wrap_map;

pub(crate) mod text_util;

#[cfg(test)]
#[path = "viewer_cues_tests.rs"]
mod viewer_cues_tests;
