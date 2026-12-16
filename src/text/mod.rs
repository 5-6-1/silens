//! Text: the highlighter, the parsers behind it, and the snapshot a frame paints.
//!
//! `encoding` stays with the library target (`src/lib.rs`), which is the only thing that declares
//! it; everything else here is used by the window.

pub(crate) mod bidi;
#[cfg(test)]
#[path = "bidi_galley_tests.rs"]
mod bidi_galley_tests;
pub(crate) mod columns;
pub(crate) mod data_images;
pub(crate) mod highlight;
pub(crate) mod highlight_overlay;
pub(crate) mod layers;
pub(crate) mod renderer;
pub(crate) mod renderer_adapter;
pub(crate) mod snapshot;
pub(crate) mod syntax_packs;
pub(crate) mod window_edges;
pub(crate) mod window_trace;
