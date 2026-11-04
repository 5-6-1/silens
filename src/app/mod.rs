//! The application object, split by responsibility so no file grows past a few
//! hundred lines.

pub(crate) mod actions;
pub(crate) mod bench;
pub(crate) mod doc;
pub(crate) mod doc_lines;
pub(crate) mod documents;
pub(crate) mod editor;
pub(crate) mod files;
pub(crate) mod find;
pub(crate) mod fonts;
pub(crate) mod frame;
pub(crate) mod menu;
pub(crate) mod overlays;
pub(crate) mod probe;
pub(crate) mod quick;
pub(crate) mod render;
pub(crate) mod rope_view;
pub(crate) mod session;
pub(crate) mod sidebar;
pub(crate) mod sidebar_tree;
pub(crate) mod startup;
pub(crate) mod status;
pub(crate) mod tabs;
pub(crate) mod text_rope;
pub(crate) mod text_source;
pub(crate) mod text_util;
pub(crate) mod viewer;
pub(crate) mod viewer_cache;
pub(crate) mod viewer_cues;
pub(crate) mod viewer_input;
pub(crate) mod viewer_metrics;
pub(crate) mod viewer_scroll;
pub(crate) mod viewer_wheel;
pub(crate) mod window;

pub(crate) use quick::QuickOpen;
