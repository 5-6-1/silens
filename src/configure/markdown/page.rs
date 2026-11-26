//! The page's own cursor: where the reader is inside the file, drawn on the projection.
//!
//! A click on the page is turned into a byte of the file — the same truth the source side keeps —
//! and the caret and its band are painted back onto the runs that cover that byte. Everything here
//! reads `flow::Drawn`, so the day the page draws itself nothing in this file changes.

use std::ops::Range;

use super::flow::Drawn;
use super::select;

/// The byte range of the file the page currently shows as selected.
pub(crate) type Selection = Range<usize>;

/// The file offset under a point of the page, if that point is over text.
pub(crate) fn offset_at(source: &str, drawn: &[Drawn], point: egui::Pos2) -> Option<usize> {
    let hit = drawn.iter().filter(|run| run.rect.contains(point)).min_by(|left, right| {
        let left = left.rect.width() * left.rect.height();
        let right = right.rect.width() * right.rect.height();
        left.total_cmp(&right)
    })?;
    select::byte_of_char(source, &hit.run, hit.char_at(point))
}

/// The rectangles a selection covers, one per line of the runs it touches.
pub(crate) fn bands(drawn: &[Drawn], source: &str, selection: Selection) -> Vec<egui::Rect> {
    let mut rects = Vec::new();
    for run in drawn {
        let covered = select::visible(source, selection.clone(), std::slice::from_ref(&run.run));
        let Some(chars) = covered.into_iter().next() else { continue };
        rects.extend(between(run, chars));
    }
    rects
}

/// The caret's rectangle at a byte of the file, as tall as the run it sits in.
pub(crate) fn caret(drawn: &[Drawn], source: &str, at: usize) -> Option<egui::Rect> {
    let run = drawn
        .iter()
        .find(|run| run.run.source.start <= at && at <= run.run.source.end)
        .or_else(|| drawn.iter().find(|run| run.run.source.start >= at))?;
    let index =
        select::visible(source, at..at.max(run.run.source.start), std::slice::from_ref(&run.run));
    let index = if index.is_empty() { char_of_byte(source, run, at) } else { index[0].start };
    let height = run.rect.height().max(1.0);
    let x = column(run, index).map_or(run.rect.min.x, |x| run.rect.min.x + x);
    Some(egui::Rect::from_min_size(egui::pos2(x, run.rect.min.y), egui::vec2(1.5, height)))
}

/// Which character of a run a file byte sits at.
fn char_of_byte(source: &str, run: &Drawn, at: usize) -> usize {
    let Some(text) = source.get(run.run.source.clone()) else { return 0 };
    let bytes = at.saturating_sub(run.run.source.start).min(text.len());
    text.get(..bytes).map_or(0, |seen| seen.chars().count())
}

/// The x a character starts at inside its run, from the run's own layout.
fn column(run: &Drawn, index: usize) -> Option<f32> {
    let galley = run.galley.as_ref()?;
    Some(galley.pos_from_cursor(egui::text::CCursor::new(index)).min.x)
}

/// The rectangles a character range covers, one per line it spans.
fn between(run: &Drawn, chars: Range<usize>) -> Vec<egui::Rect> {
    let (Some(start), Some(end)) =
        (column(run, chars.start), column(run, chars.end.max(chars.start)))
    else {
        return vec![run.rect];
    };
    if chars.end <= chars.start {
        return Vec::new();
    }
    let top = run.rect.min.y;
    let bottom = run.rect.max.y;
    vec![egui::Rect::from_min_max(
        egui::pos2(run.rect.min.x + start.min(end), top),
        egui::pos2(run.rect.min.x + start.max(end), bottom),
    )]
}

/// Paint the selection and the caret onto the page.
pub(crate) fn paint(
    painter: &egui::Painter, drawn: &[Drawn], source: &str, selection: Selection,
    palette: &crate::theme::Palette,
) {
    for rect in bands(drawn, source, selection.clone()) {
        painter.rect_filled(rect, 0.0, palette.selection);
    }
    if let Some(rect) = caret(drawn, source, selection.end) {
        painter.rect_filled(rect, 0.0, palette.accent);
    }
}

#[cfg(test)]
#[path = "page_tests.rs"]
mod tests;
