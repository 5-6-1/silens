//! A second text surface over the same document: its own scroll, its own wrap index.
//!
//! The page of a Markdown tab owns `TabView`; a source column beside it needs the same caches
//! without a second `TabState`, so they live here. Nothing in this struct is a copy of the
//! document — every field is a way of *looking* at it, which is why two surfaces can share one
//! `Doc` and stay in step by construction.

use crate::app::brackets;
use crate::app::edit::folds;
use crate::app::view::{row_width, syntax_rows, viewer_cache, wrap_map};

/// The caches one text surface needs to be drawn and scrolled.
pub(crate) struct Pane {
    /// Where the view is, in points.
    pub(crate) offset: f32,
    /// Horizontal scroll, for rows too long to fit.
    pub(crate) x_offset: f32,
    pub(crate) rows: viewer_cache::RowCache,
    pub(crate) wrap_cache: Option<wrap_map::WrapMap>,
    pub(crate) wrap_width: f32,
    pub(crate) wrap_pin: Option<usize>,
    pub(crate) folds: folds::Folds,
    pub(crate) syntax: syntax_rows::SyntaxRows,
    pub(crate) row_width: Option<row_width::RowWidth>,
    pub(crate) brackets: Option<brackets::Depths>,
    /// The caret this surface last scrolled to, so it follows only when the caret moves.
    pub(crate) followed: usize,
}

impl Default for Pane {
    fn default() -> Self {
        Self {
            offset: 0.0,
            x_offset: 0.0,
            rows: viewer_cache::RowCache::default(),
            wrap_cache: None,
            wrap_width: 0.0,
            wrap_pin: None,
            folds: folds::Folds::default(),
            syntax: syntax_rows::SyntaxRows::default(),
            row_width: None,
            brackets: None,
            followed: 0,
        }
    }
}
