//! Neutral view geometry and text measurement shared by configurations.
//!
//! These modules know about documents, geometry and fonts, but nothing about the shell or
//! configuration dispatch. The shell re-exports them under its old `crate::app::view::…` names.

pub(crate) use crate::geometry::rows as geometry;

pub(crate) mod brackets;
pub(crate) mod canvas_settings;
pub(crate) mod caret_blink;
pub(crate) mod complete;
pub(crate) mod complete_view;
pub(crate) mod fold_gutter;
pub(crate) mod lsp_completion_columns;
pub(crate) mod lsp_panel;
pub(crate) mod lsp_signature;
pub(crate) mod lsp_windows;
pub(crate) mod mapping;
pub(crate) mod rainbow;
pub(crate) mod row_width;
pub(crate) mod syntax_rows;
pub(crate) mod text_util;
pub(crate) mod view_input;
pub(crate) mod view_snapshot;
pub(crate) mod viewer;
pub(crate) mod viewer_anchor;
pub(crate) mod viewer_cache;
pub(crate) mod viewer_caret;
pub(crate) mod viewer_cue_marks;
pub(crate) mod viewer_cue_span;
pub(crate) mod viewer_cues;
pub(crate) mod viewer_debug;
pub(crate) mod viewer_follow;
pub(crate) mod viewer_hit;
pub(crate) mod viewer_ime;
pub(crate) mod viewer_lsp;
pub(crate) mod viewer_metrics;
pub(crate) mod viewer_mixed;
pub(crate) mod viewer_overlay;
pub(crate) mod viewer_rows;
pub(crate) mod viewer_rtl;
pub(crate) mod viewer_selection;
pub(crate) mod viewer_settings;
pub(crate) mod viewer_wheel;
pub(crate) mod viewer_xscroll;
pub(crate) mod visual_row;
pub(crate) mod visual_width;
pub(crate) mod wrap;
pub(crate) mod wrap_hold;
pub(crate) mod wrap_map;
