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
    font.size.to_bits().hash(&mut hasher);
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

/// Measure the widths the wrap model needs, from the font that will draw the text.
///
/// One galley of narrow characters and one of wide ones, so a family change is picked up:
/// the same size in a wider face must wrap earlier, or its lines run off the right edge.
pub(crate) fn wrap_metrics(ui: &egui::Ui, font: &egui::FontId) -> super::wrap::Metrics {
    let narrow = width(ui, "MMMMMMMMMM", font) / 10.0;
    let wide = width(ui, "中中中中中", font) / 5.0;
    if narrow <= 0.0 || wide <= 0.0 {
        return super::wrap::Metrics::estimate(font.size);
    }
    super::wrap::Metrics { narrow, wide: wide.max(narrow) }
}
