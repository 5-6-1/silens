//! Geometry both halves of the program agree on: the four kinds of index, and where a row sits.
//!
//! This module knows nothing about egui, the document model, or any configuration. A page that
//! draws text (the viewer) and a page that lays its own text out (the Markdown render) both need
//! the same answer to "which row is under this y", and having the answer live inside either one
//! of them made the other depend on it. Here neither does: `app::view` and `configure` are two
//! consumers of one definition.

pub(crate) mod coords;
pub(crate) mod rows;
