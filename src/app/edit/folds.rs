//! App-side fold adapter module.
//!
//! The pure fold model lives in `crate::folds`; the shell keeps its old path through these
//! re-exports and adds the window-level actions in the sibling adapter files.

pub(crate) use crate::folds::Folds;
