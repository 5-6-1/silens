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
#[path = "layout/view_settings_host.rs"]
mod view_settings_host;

// Geometry lives in `crate::geometry`; these names stay so the view's own paths keep reading
// short. A re-export, not a second definition.
pub(crate) use crate::geometry::rows as geometry;

#[path = "render/links.rs"]
pub(crate) mod links;
#[path = "layout/places.rs"]
pub(crate) mod places;
#[path = "render/render.rs"]
pub(crate) mod render;
#[path = "glide/viewer_input_frame.rs"]
pub(crate) mod viewer_input_frame;
pub(crate) use crate::view::{
    caret_blink, row_width, syntax_rows, text_util, view_snapshot, viewer, viewer_cache,
    viewer_hit, viewer_metrics, viewer_settings, wrap, wrap_hold, wrap_map,
};
#[path = "layout/viewport_watch.rs"]
pub(crate) mod viewport_watch;
#[path = "layout/window_size.rs"]
pub(crate) mod window_size;

#[cfg(test)]
#[path = "render/viewer_cues_tests.rs"]
mod viewer_cues_tests;

#[cfg(test)]
#[path = "glide/viewer_wrap_long_tests.rs"]
mod viewer_wrap_long_tests;
