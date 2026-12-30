//! The editing side: the document model, its editor, and the rules that write into them.
//!
//! The group re-exports its parent so a file here keeps saying `super::doc`, and the parent
//! re-exports the group so the rest of the crate keeps its old names (`crate::app::editor_model`).

/// The parent's names, so a file here keeps the paths it was moved with.
use super::*;

#[path = "storage/atomic.rs"]
pub(crate) mod atomic;
#[path = "insert/auto_indent.rs"]
pub(crate) mod auto_indent;
#[path = "insert/auto_pair.rs"]
pub(crate) mod auto_pair;
#[path = "insert/brackets.rs"]
pub(crate) mod brackets;
#[path = "storage/buffer.rs"]
pub(crate) mod buffer;
#[path = "storage/dirty.rs"]
pub(crate) mod dirty;
#[path = "document/doc.rs"]
pub(crate) mod doc;
#[path = "insert/doc_hash.rs"]
pub(crate) mod doc_hash;
#[path = "insert/doc_mapped.rs"]
pub(crate) mod doc_mapped;
#[path = "document/document_commands.rs"]
pub(crate) mod document_commands;
#[path = "storage/document_tool.rs"]
pub(crate) mod document_tool;
#[path = "document/documents.rs"]
pub(crate) mod documents;
#[path = "insert/edit_budget.rs"]
pub(crate) mod edit_budget;
#[path = "document/editor.rs"]
pub(crate) mod editor;
#[path = "document/editor_model.rs"]
pub(crate) mod editor_model;
#[path = "document/editor_read.rs"]
pub(crate) mod editor_read;
#[path = "folds/fold_gutter.rs"]
pub(crate) mod fold_gutter;
#[path = "folds/fold_headings.rs"]
pub(crate) mod fold_headings;
#[path = "folds/fold_rule.rs"]
pub(crate) mod fold_rule;
#[path = "folds/fold_scan.rs"]
pub(crate) mod fold_scan;
#[path = "folds/fold_tags.rs"]
pub(crate) mod fold_tags;
#[path = "folds/folds.rs"]
pub(crate) mod folds;
#[path = "document/helix_command_run.rs"]
pub(crate) mod helix_command_run;
#[path = "storage/members.rs"]
pub(crate) mod members;
#[path = "document/range.rs"]
pub(crate) mod range;
#[path = "storage/readonly_notice.rs"]
pub(crate) mod readonly_notice;
#[path = "save/save.rs"]
pub(crate) mod save;
#[path = "save/save_gate.rs"]
pub(crate) mod save_gate;
#[path = "storage/session.rs"]
pub(crate) mod session;
#[path = "storage/session_line.rs"]
pub(crate) mod session_line;
#[path = "insert/settings_write.rs"]
pub(crate) mod settings_write;
#[path = "storage/tab_state.rs"]
pub(crate) mod tab_state;
