//! The view: one draw path (`viewer::view`) and everything it measures or paints.
//!
//! The group re-exports its parent so a file here keeps saying `super::doc`, and the parent
//! re-exports the group so the rest of the crate keeps its old names (`crate::app::viewer_metrics`).

/// The parent's names, so a file here keeps the paths it was moved with.
use super::*;

#[path = "layout/binary_body.rs"]
pub(crate) mod binary_body;
#[path = "wrap/buffer_seed.rs"]
pub(crate) mod buffer_seed;
#[path = "layout/host.rs"]
mod host;

// Geometry lives in `crate::geometry`; these names stay so the view's own paths keep reading
// short. A re-export, not a second definition.
pub(crate) use crate::geometry::{coords, rows as geometry};

#[path = "render/links.rs"]
pub(crate) mod links;
#[path = "layout/places.rs"]
pub(crate) mod places;
#[path = "render/rainbow.rs"]
pub(crate) mod rainbow;
#[path = "render/render.rs"]
pub(crate) mod render;
#[path = "wrap/row_width.rs"]
pub(crate) mod row_width;
#[path = "render/syntax_rows.rs"]
pub(crate) mod syntax_rows;
#[path = "layout/view_snapshot.rs"]
pub(crate) mod view_snapshot;
#[path = "glide/viewer.rs"]
pub(crate) mod viewer;
#[path = "glide/viewer_anchor.rs"]
pub(crate) mod viewer_anchor;
#[path = "glide/viewer_caret.rs"]
pub(crate) mod viewer_caret;
#[path = "render/viewer_cue_marks.rs"]
pub(crate) mod viewer_cue_marks;
#[path = "render/viewer_cue_span.rs"]
pub(crate) mod viewer_cue_span;
#[path = "glide/viewer_debug.rs"]
pub(crate) mod viewer_debug;
#[path = "viewer_input/viewer_follow.rs"]
pub(crate) mod viewer_follow;
#[path = "glide/viewer_input_frame.rs"]
pub(crate) mod viewer_input_frame;
#[path = "render/viewer_lsp.rs"]
pub(crate) mod viewer_lsp;
pub(crate) use crate::view::{
    caret_blink, text_util, viewer_cache, viewer_cues, viewer_hit, viewer_metrics, viewer_mixed,
    viewer_rtl, viewer_wheel, visual_row, wrap, wrap_map,
};
#[path = "viewer_input/viewer_rows.rs"]
mod viewer_rows;
#[path = "viewer_input/viewer_selection.rs"]
pub(crate) mod viewer_selection;
#[path = "viewer_input/viewer_settings.rs"]
pub(crate) mod viewer_settings;
#[path = "viewer_input/viewer_xscroll.rs"]
pub(crate) mod viewer_xscroll;
#[path = "layout/viewport_watch.rs"]
pub(crate) mod viewport_watch;
#[path = "layout/window_size.rs"]
pub(crate) mod window_size;
#[path = "wrap/wrap_hold.rs"]
pub(crate) mod wrap_hold;

#[cfg(test)]
#[path = "render/viewer_cues_tests.rs"]
mod viewer_cues_tests;

#[cfg(test)]
#[path = "glide/viewer_wrap_long_tests.rs"]
mod viewer_wrap_long_tests;
