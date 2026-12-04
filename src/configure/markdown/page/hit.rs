//! Where a press lands, and what the caret does between frames: the run under a point, the box
//! or picture it belongs to, the band a selection paints, and the caret's blink. Everything here is
//! arithmetic over `flow::Drawn`, so it can be tested without a window.

use std::ops::Range;

use super::super::flow::Drawn;

/// The bytes the editor is showing as selected, or the caret alone when it has no selection.
pub(crate) fn span(caret: usize, selection: Option<(usize, usize)>) -> Range<usize> {
    match selection {
        Some((anchor, head)) => anchor.min(head)..anchor.max(head),
        None => caret..caret,
    }
}

/// Whether the caret is lit `since` seconds after it was last woken, and how long until the next
/// change. The beat itself lives in one place for every configuration
/// ([`crate::app::view::caret_blink`]): two copies of a half second drift apart, and the page would
/// blink to a different clock than the text beside it.
pub(crate) fn blink(since: f64) -> (bool, f64) {
    crate::app::view::caret_blink::blink(since)
}

/// The file offset under a point, if that point is over a run: the strict form the tests ask
/// for, where [`caret::near`] would also answer for the empty space beside a line.
#[cfg(test)]
pub(crate) fn offset_at(source: &str, drawn: &[Drawn], point: egui::Pos2) -> Option<usize> {
    let hit = hit_at(drawn, point)?;
    super::super::select::byte_of_char(source, &hit.run, hit.char_at(point))
}

pub(crate) fn hit_at(drawn: &[Drawn], point: egui::Pos2) -> Option<&Drawn> {
    drawn.iter().filter(|run| run.rect.contains(point)).min_by(|left, right| {
        let left = left.rect.width() * left.rect.height();
        let right = right.rect.width() * right.rect.height();
        left.total_cmp(&right)
    })
}

/// A byte of the file the page can speak for: the last character boundary at or before it.
pub(crate) fn clamp(shown: &str, at: usize) -> usize {
    let mut at = at.min(shown.len());
    while at > 0 && !shown.is_char_boundary(at) {
        at -= 1;
    }
    at
}

/// The line whose task box sits under `point`: the box is a thing to press, not a caret place.
/// How far past the box a press still counts: the ring is drawn outside the glyph.
const BOX: egui::Vec2 = egui::vec2(14.0, 5.0);

pub(crate) fn task_at(drawn: &[Drawn], point: egui::Pos2) -> Option<usize> {
    drawn
        .iter()
        // The ring is wider than the glyph: the whole leading gutter counts as the box.
        .find(|run| run.run.text.starts_with(['☐', '☑']) && run.rect.expand2(BOX).contains(point))
        .map(|run| run.run.source.start)
}

/// A painted image has no cells: clicking it selects its whole Markdown construct.
pub(crate) fn picture_at(drawn: &[Drawn], point: egui::Pos2) -> Option<Range<usize>> {
    let hit = hit_at(drawn, point)?;
    hit.galley.is_none().then(|| hit.run.picture.clone()).flatten()
}

/// The words and the address of the picture under `point`, with the span they are written in.
/// One run is the whole `![description](address)`: the reader edits the two things it holds.
pub(crate) fn picture_ask(
    drawn: &[Drawn], shown: &str, point: egui::Pos2,
) -> Option<(Range<usize>, String, String)> {
    let hit = hit_at(drawn, point)?;
    if hit.galley.is_some() {
        return None;
    }
    let span = hit.run.picture.clone()?;
    let url = hit.run.url.clone().unwrap_or_default();
    // A block picture keeps the whole `![description](address)` as its run, because that is the
    // text a reader edits; the description is the part between the brackets.
    let raw = shown.get(span.clone()).unwrap_or_default();
    let alt = raw
        .strip_prefix("![")
        .and_then(|rest| rest.split_once("]("))
        .map(|(alt, _)| alt.to_owned())
        .unwrap_or_default();
    Some((span, alt, url))
}

/// The address of the link under the pointer, if the pointer is on the link's own text.
///
/// [`caret::near`] answers for the nearest run even when nothing is under the pointer, which made
/// a click several lines away land on a link in the same column. A link is clickable where it is
/// drawn, so this only looks at the rectangles themselves.
pub(crate) fn link_under(drawn: &[Drawn], point: egui::Pos2) -> Option<String> {
    let slack = egui::vec2(1.0, 1.0);
    drawn
        .iter()
        .find(|run| run.run.url.is_some() && run.rect.expand2(slack).contains(point))
        .and_then(|run| run.run.url.clone())
}

#[cfg(test)]
#[path = "../page_blink_tests.rs"]
mod blink_tests;
