//! Text: the highlighter, the parsers behind it, and the snapshot a frame paints.
//!
//! `encoding` stays with the library target (`src/lib.rs`), which is the only thing that declares
//! it; everything else here is used by the window.

#[path = "layout/bidi.rs"]
pub(crate) mod bidi;
#[cfg(test)]
#[path = "layout/bidi_galley_tests.rs"]
mod bidi_galley_tests;
#[path = "layout/columns.rs"]
pub(crate) mod columns;
#[path = "layout/data_images.rs"]
pub(crate) mod data_images;
#[path = "mark/highlight.rs"]
pub(crate) mod highlight;
#[path = "mark/highlight_overlay.rs"]
pub(crate) mod highlight_overlay;
#[path = "mark/layers.rs"]
pub(crate) mod layers;
#[path = "layout/renderer.rs"]
pub(crate) mod renderer;
#[path = "layout/renderer_adapter.rs"]
pub(crate) mod renderer_adapter;
#[path = "layout/snapshot.rs"]
pub(crate) mod snapshot;
#[path = "mark/syntax_packs.rs"]
pub(crate) mod syntax_packs;
#[path = "window/window_edges.rs"]
pub(crate) mod window_edges;
#[path = "window/window_trace.rs"]
pub(crate) mod window_trace;
