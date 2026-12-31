//! The neutral document model: text, undo, selections and edit authority.
//!
//! Nothing here knows about the application shell, configurations or drawing. The shell
//! re-exports these names under its old `crate::app::…` paths while callers move over.

pub(crate) mod auto_indent;
pub(crate) mod auto_pair;
pub(crate) mod doc;
pub(crate) mod doc_mapped;
#[path = "editor_model.rs"]
pub(crate) mod editor_model;
#[path = "editor_read.rs"]
mod editor_read;
pub(crate) mod range;
