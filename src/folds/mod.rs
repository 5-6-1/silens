//! Pure block-folding model shared by the shell and configurations.
//!
//! The model knows document rows, fold rules and scan state; the window-level actions that need
//! the application tab live in the shell as adapters over this module.

pub(crate) use crate::doc_model::doc;
pub(crate) mod fold_headings;
pub(crate) mod fold_rule;
pub(crate) mod fold_scan;
pub(crate) mod fold_tags;
mod model;

pub(crate) use model::Folds;
