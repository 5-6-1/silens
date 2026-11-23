//! Keeping the wrap index alive while the window changes size.
//!
//! The index is measured a few rows a frame, so a four-million-row file becomes wrap-ready in a
//! few seconds without any frame blocking. A width that is still moving is a different matter:
//! throwing the index away and re-measuring it at every pixel of a drag is what makes resizing a
//! big file feel stuck, and none of those measurements survives the next pixel anyway. So the map
//! is left as it was while the width moves, and rebuilt for the width that stayed.
//!
//! The reader's place is kept as a *row*, not as a pixel offset: the same row sits at the top
//! before and after the width changes, even though the pixels it occupies changed underneath.

use super::doc::Doc;
use super::text_util::row_height;
use super::viewer_settings::ViewSettings;
use super::wrap::Metrics;
use super::wrap_map::WrapMap;

/// What the wrap index is doing this frame, for the spinner in the middle of the view.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(crate) enum Phase {
    /// Measured for this width, or not wrapping at all.
    #[default]
    Idle,
    /// The window edge is still moving; the index on screen is the one for the old width.
    Moving,
    /// A fresh index for the settled width is being measured.
    Building { measured: usize, rows: usize },
}

impl Phase {
    /// How much of the index exists, when there is anything to report.
    pub(crate) fn fraction(self) -> Option<f32> {
        match self {
            Phase::Building { measured, rows } if rows > 0 => {
                Some((measured as f32 / rows as f32).clamp(0.0, 1.0))
            }
            _ => None,
        }
    }
}

/// What the step wants the view to do besides measuring.
#[derive(Clone, Copy, Default)]
pub(crate) struct Hold {
    pub(crate) phase: Phase,
    /// The pixel offset that keeps the pinned row at the top, when there is a row to hold.
    pub(crate) offset: Option<f32>,
}

/// The document row at the top of the view, for keeping a reader's place across a width change.
pub(crate) fn top_row(settings: &ViewSettings<'_>, doc: &Doc, viewport_h: f32) -> Option<usize> {
    if !settings.wrap_enabled {
        return None;
    }
    let mapping = settings.mapping();
    let row_h = row_height(settings.font_size);
    let lines = mapping.total(super::coords::Row::of(doc.line_count())).max(1);
    let (first, _) = super::text_util::visible_rows(settings.offset, viewport_h, row_h, lines);
    Some(mapping.row(first).get())
}

/// Step the index for this frame, if the width is worth measuring yet.
///
/// `top_row` is the document row at the top of the view before this frame's layout, so a rebuild
/// can put the same row back at the top. A repaint is asked for only while there is more to
/// measure, so an idle view rests.
pub(crate) fn step(
    ui: &egui::Ui, doc: &Doc, settings: &mut ViewSettings<'_>, usable: f32, metrics: Metrics,
    top_row: Option<usize>,
) -> Hold {
    *settings.wrap_width = usable;
    let elsewhere = settings.wrap_measured_elsewhere;
    // A first sight has nothing to protect: the map is built straight away, and only a map that
    // already exists is kept across a width that is still moving. Asking the map itself (rather
    // than comparing one frame with the last) is what keeps a drag from rebuilding the index on
    // every pixel: a rebuild costs a slice of measurement, and the next pixel discards it.
    if settings.wrap_cache.as_mut().is_some_and(|map| map.settling(usable)) {
        return Hold { phase: Phase::Moving, offset: None };
    }
    let stale = settings
        .wrap_cache
        .as_ref()
        .is_none_or(|map| !map.matches(usable, metrics) || map.rows() != doc.line_count());
    if stale {
        *settings.wrap_cache = Some(WrapMap::new(usable, metrics, doc.line_count()));
        // The row the reader was looking at goes back to the top of the new layout.
        if let Some(pin) = settings.wrap_pin.take() {
            *pin = top_row;
        }
    }
    // While a fresh index is still missing rows, the top row is held there: rows measured later
    // may turn out to hold more than one visual line, and that pushes the text *up* by exactly
    // those lines instead of scrolling the reader somewhere else.
    let mut held = None;
    if let Some(slot) = settings.wrap_pin.as_mut()
        && let Some(row) = **slot
    {
        let complete = settings.wrap_cache.as_ref().is_some_and(|map| map.is_complete());
        if complete {
            **slot = None;
        } else if let Some(map) = settings.wrap_cache.as_ref() {
            let visual = map.first_visual_estimate(row);
            held = Some(visual as f32 * row_height(settings.font_size));
        }
    }
    // A mapping is measured by a worker at full speed; stepping here as well would interleave two
    // writers into one index.
    let mut phase = Phase::Idle;
    if let Some(map) = settings.wrap_cache.as_mut() {
        if !map.is_complete() {
            phase = Phase::Building { measured: map.measured(), rows: map.rows() };
        }
        if !map.is_complete() && !elsewhere && map.extend_within(doc, super::wrap_map::INDEX_BUDGET)
        {
            ui.ctx().request_repaint();
        }
    }
    Hold { phase, offset: held }
}
