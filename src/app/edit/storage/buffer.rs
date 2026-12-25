//! The buffer a tab gets, and the baseline it is judged against.
//!
//! Both of these used to be built twice — once by the open path, once by the render side's
//! `ensure_buffer` — from different text: the open path has only the loaded window, the render
//! side loads the whole file. Two constructions of one fact is exactly how "未保存" flips on a
//! tab nobody touched, so the construction lives here and both callers ask for it.

use crate::*;

/// The buffer for a tab, and the baseline `未保存` is judged against.
///
/// A file becomes a rope over the whole file; a document with no file of its own (an untitled
/// tab, or one that is routed) keeps the text that was loaded for it.
pub(crate) fn build(
    path: Option<&std::path::Path>, loaded: String, crlf: bool,
) -> (crate::app::doc::Doc, Snapshot) {
    let doc = path
        .and_then(|path| crate::app::doc::Doc::load(path).ok())
        .unwrap_or_else(|| crate::app::doc::Doc::new(loaded));
    let saved = Snapshot::of(&doc.text(), crlf);
    (doc, saved)
}

/// The baseline of a tab that has no buffer yet: the text it loaded, not the whole file.
///
/// A big file opens without a rope, so there is nothing but the window to hash. It sits next to
/// [`build`] so the two baselines are read together, and so it is plain that this one is
/// provisional: the moment the tab is opened for editing, `ensure_buffer` replaces it with the
/// whole-file baseline.
pub(crate) fn window_baseline(text: &str, crlf: bool) -> Snapshot {
    Snapshot::of(text, crlf)
}

#[cfg(test)]
#[path = "buffer_tests.rs"]
mod buffer_tests;
