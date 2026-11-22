//! The editing side: the document model, its editor, and the rules that write into them.
//!
//! The group re-exports its parent so a file here keeps saying `super::doc`, and the parent
//! re-exports the group so the rest of the crate keeps its old names (`crate::app::editor_model`).

/// The parent's names, so a file here keeps the paths it was moved with.
use super::*;

pub(crate) mod auto_indent;
pub(crate) mod auto_pair;
pub(crate) mod brackets;
pub(crate) mod dirty;
pub(crate) mod doc;
pub(crate) mod doc_hash;
pub(crate) mod doc_mapped;
pub(crate) mod documents;
pub(crate) mod edit_budget;
pub(crate) mod editor;
pub(crate) mod editor_model;
pub(crate) mod editor_read;
pub(crate) mod fold_gutter;
pub(crate) mod fold_headings;
pub(crate) mod fold_rule;
pub(crate) mod fold_scan;
pub(crate) mod fold_tags;
pub(crate) mod folds;
pub(crate) mod markdown_format;
pub(crate) mod markdown_table;
pub(crate) mod markdown_task;
pub(crate) mod readonly_notice;
pub(crate) mod save;
pub(crate) mod session;
pub(crate) mod tab_state;
