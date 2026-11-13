//! Keeping the wrap index alive while the window changes size.
//!
//! The index is measured a few rows a frame, so a four-million-row file becomes wrap-ready in a
//! few seconds without any frame blocking. A width that is still moving is a different matter:
//! throwing the index away and re-measuring it at every pixel of a drag is what makes resizing a
//! big file feel stuck, and none of those measurements survives the next pixel anyway. So the map
//! is left as it was while the width moves, and rebuilt for the width that stayed.

use super::doc::Doc;
use super::viewer_settings::ViewSettings;
use super::wrap::Metrics;
use super::wrap_map::WrapMap;

/// Step the index for this frame, if the width is worth measuring yet.
///
/// A repaint is asked for only while there is more to measure, so an idle view rests.
pub(crate) fn step(
    ui: &egui::Ui, doc: &Doc, settings: &mut ViewSettings<'_>, usable: f32, metrics: Metrics,
) {
    // Three fields, borrowed one at a time so the frame can still read the rest of the view.
    let width = *settings.wrap_width;
    *settings.wrap_width = usable;
    let elsewhere = settings.wrap_measured_elsewhere;
    // A first sight has nothing to protect: the map is built straight away, and only a map that
    // already exists is kept across a width that is still moving.
    if (width - usable).abs() >= 0.5 && settings.wrap_cache.is_some() {
        return;
    }
    let stale = settings
        .wrap_cache
        .as_ref()
        .is_none_or(|map| !map.matches(usable, metrics) || map.rows() != doc.line_count());
    if stale {
        *settings.wrap_cache = Some(WrapMap::new(usable, metrics, doc.line_count()));
    }
    // A mapping is measured by a worker at full speed; stepping here as well would interleave two
    // writers into one index.
    if let Some(map) = settings.wrap_cache.as_mut()
        && !map.is_complete()
        && !elsewhere
        && map.extend_within(doc, super::wrap_map::INDEX_BUDGET)
    {
        ui.ctx().request_repaint();
    }
}
