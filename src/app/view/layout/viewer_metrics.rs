//! Real font metrics for placing the caret, the selection edge, and search bands.
//!
//! The viewer draws text with egui's galley, which knows the true width of every glyph, but
//! it used to *place* the caret by multiplying a character count by `font_size * 0.6`. That
//! estimate is wrong for anything but pure ASCII monospace — on a Chinese line the caret
//! drifted about 15%, which is exactly what the reader saw. Measuring the prefix instead
//! costs one layout of one line, and removes the guess.

use egui::{Color32, FontId, Ui};

/// Width, in points, of `text` rendered with `font`.
pub(crate) fn width(ui: &Ui, text: &str, font: &FontId) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    ui.ctx().fonts_mut(|fonts| {
        // The colour does not matter: layout only needs the metrics.
        fonts.layout_no_wrap(text.to_owned(), font.clone(), Color32::PLACEHOLDER).size().x
    })
}

thread_local! {
    /// Prefix widths of the last measured line, so a drag re-measures once per line
    /// instead of laying out each candidate column.
    static PREFIXES: std::cell::RefCell<Option<(u64, f32, Vec<f32>)>> =
        const { std::cell::RefCell::new(None) };
}

/// The column whose boundary is nearest to `target` points from the line's start.
///
/// One galley per line, then a binary search over its cached prefix widths.
pub(crate) fn column_at(ui: &Ui, text: &str, font: &FontId, target: f32) -> usize {
    let widths = prefix_widths(ui, text, font);
    let mut low = 0usize;
    let mut high = widths.len() - 1;
    while low < high {
        let middle = (low + high).div_ceil(2);
        if widths[middle] <= target {
            low = middle;
        } else {
            high = middle - 1;
        }
    }
    // Round to the nearest boundary rather than always rounding down.
    if low + 1 < widths.len() && target > (widths[low] + widths[low + 1]) * 0.5 {
        low += 1;
    }
    low
}

/// Screen x of the cell at `index`, relative to the start of `text`.
///
/// The same galley the row draws is the only honest source: egui rounds every glyph's position, so
/// adding advances (`width` of a prefix) drifts from where the glyphs actually land — on a 13
/// character line the two disagreed by 0.8 px, and the caret sat beside its own character.
pub(crate) fn offset(ui: &Ui, text: &str, font: &FontId, index: usize) -> f32 {
    let widths = prefix_widths(ui, text, font);
    let last = widths.len() - 1;
    widths[index.min(last)]
}

/// Prefix widths of `text`: entry `i` is the cursor x at character `i`, and the last entry the
/// whole string.
///
/// Cached because a frame asks for many columns of the same line: one layout, then lookups.
fn prefix_widths(ui: &Ui, text: &str, font: &FontId) -> Vec<f32> {
    use std::hash::{Hash, Hasher};
    if text.is_empty() {
        return vec![0.0];
    }
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut hasher);
    // The size alone is not the font: at one size the monospace face and a proportional one
    // measure the same text differently, and a key that ignores the family handed the caret
    // the widths of whichever face was measured first — the block sat where the monospace
    // glyphs would have ended, not where the reader's font ended.
    font.size.to_bits().hash(&mut hasher);
    font.family.hash(&mut hasher);
    let key = hasher.finish();
    PREFIXES.with(|cache| {
        if let Some((cached, _, widths)) = cache.borrow().as_ref()
            && *cached == key
        {
            return widths.clone();
        }
        // One layout for the whole line, then positional lookups on the galley.
        let galley = ui.ctx().fonts_mut(|fonts| {
            fonts.layout_no_wrap(text.to_owned(), font.clone(), Color32::PLACEHOLDER)
        });
        let mut widths = Vec::with_capacity(text.chars().count() + 1);
        widths.push(0.0);
        for index in 1..=text.chars().count() {
            let cursor = galley.pos_from_cursor(egui::text::CCursor::new(index));
            widths.push(cursor.min.x);
        }
        let total = widths.last().copied().unwrap_or(0.0);
        *cache.borrow_mut() = Some((key, total, widths.clone()));
        widths
    })
}

/// What the viewer needs to place one row of text: how tall the font draws a line, and how wide
/// its two character classes are.
///
/// The height is measured rather than assumed as `1.5 × size`. That ratio is right only for the
/// faces that happen to have that line gap: a reader's own face can be taller, and then a row's
/// descenders reach into the row below, or shorter, and every second row looks over-spaced.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RowMetrics {
    /// How tall one line is, in points, as this font draws it.
    pub(crate) height: f32,
    /// Advance of ordinary (narrow) characters.
    pub(crate) narrow: f32,
    /// Advance of East-Asian wide characters.
    pub(crate) wide: f32,
}

thread_local! {
    /// The last measurement, keyed by font. One page asks for the same font several times a
    /// frame (row height, wrap metrics, the caret), and each measurement lays out two galleys.
    static ROWS: std::cell::RefCell<Option<(u64, RowMetrics)>> =
        const { std::cell::RefCell::new(None) };
}

/// The row geometry of `font`, measured once per font per caller.
pub(crate) fn row_metrics(ui: &egui::Ui, font: &egui::FontId) -> RowMetrics {
    row_metrics_at(ui.ctx(), font)
}

/// `row_metrics` where only the context is at hand, as in the Markdown flow.
pub(crate) fn row_metrics_at(ctx: &egui::Context, font: &egui::FontId) -> RowMetrics {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    font.size.to_bits().hash(&mut hasher);
    font.family.hash(&mut hasher);
    let key = hasher.finish();
    if let Some((cached, metrics)) = ROWS.with(|slot| *slot.borrow())
        && cached == key
    {
        return metrics;
    }
    let measured = ctx.fonts_mut(|fonts| {
        let colour = Color32::PLACEHOLDER;
        // A line with both a descender and a wide glyph: the tallest and the widest in one.
        let line = fonts.layout_no_wrap("Ag国".to_owned(), font.clone(), colour);
        // A single unwrapped line: the galley's own height is the row height.
        let height = line.size().y.max(1.0);
        let narrow =
            fonts.layout_no_wrap("MMMMMMMMMM".to_owned(), font.clone(), colour).size().x / 10.0;
        let wide =
            fonts.layout_no_wrap("中中中中中".to_owned(), font.clone(), colour).size().x / 5.0;
        RowMetrics { height, narrow, wide: wide.max(narrow) }
    });
    ROWS.with(|slot| *slot.borrow_mut() = Some((key, measured)));
    measured
}

/// The width text is laid out in, snapped to whole character columns.
///
/// A drag moves the window edge one pixel at a time, and wrapping to a pixel grid rebuilt the
/// index and re-shaped every visible row for a change the text cannot even see — which is what
/// made a resize cost a frame per pixel. One narrow advance is the grid the layout already uses,
/// so a resize that stays inside a column changes nothing at all.
pub(crate) fn usable_width(clip: egui::Rect, gutter: f32, metrics: &super::wrap::Metrics) -> f32 {
    let raw = (clip.width() - gutter - 6.0).max(40.0);
    let cell = metrics.narrow.max(1.0);
    ((raw / cell).floor() * cell).max(cell)
}

#[cfg(test)]
mod tests {
    use super::usable_width;

    fn metrics() -> super::super::wrap::Metrics {
        super::super::wrap::Metrics { narrow: 8.0, wide: 16.0 }
    }

    fn window(width: f32) -> egui::Rect {
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 400.0))
    }

    #[test]
    fn a_family_at_the_same_size_is_measured_with_its_own_widths() {
        let ctx = egui::Context::default();
        let text = "WWWWWWWWWWWW";
        let (mut mono, mut serif) = (0.0, 0.0);
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            mono = super::offset(ui, text, &egui::FontId::monospace(14.0), 12);
            let face = egui::FontId::new(14.0, egui::FontFamily::Proportional);
            serif = super::offset(ui, text, &face, 12);
        });
        out.textures_delta.clear();
        assert!(
            (mono - serif).abs() > 0.5,
            "one size, two families, one cache entry: {mono} vs {serif}"
        );
    }

    #[test]
    fn a_drag_that_stays_inside_one_column_leaves_the_width_alone() {
        let metrics = metrics();
        let (base, gutter) = (894.0, 40.0);
        let start = usable_width(window(base), gutter, &metrics);
        let raw = base - gutter - 6.0;
        // Pixels left before the bucket the start window sits in is full.
        let left = (start + metrics.narrow - raw - 1.0).max(0.0);
        assert!(left >= 4.0, "the fixture must start well inside a column, got {left}");
        for extra in 1..=(left as u32) {
            assert_eq!(
                usable_width(window(base + extra as f32), gutter, &metrics),
                start,
                "a drag of {extra} px must not re-wrap: the text grid cannot see it"
            );
        }
    }

    #[test]
    fn a_drag_onto_the_next_column_moves_the_width_by_that_column() {
        let metrics = metrics();
        let start = usable_width(window(900.0), 40.0, &metrics);
        let next = usable_width(window(900.0 + metrics.narrow), 40.0, &metrics);
        assert!(
            (next - start - metrics.narrow).abs() < 1e-3,
            "{next} should be one column past {start}"
        );
    }
}
