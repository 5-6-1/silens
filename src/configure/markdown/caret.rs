//! Where the caret goes next, and what a selection paints.
//!
//! The page holds no characters of its own: a caret is a byte of the file, and the little that
//! has to be known to move it — one character left, one line down, the word under the pointer —
//! is read back off the runs the page drew. Everything here is arithmetic over `flow::Drawn`, so
//! the movements can be tested without a window.

use std::ops::Range;

use super::flow::Drawn;
use super::select;

/// How far a point is from a rectangle, in points: zero when it is inside.
fn gap(rect: egui::Rect, point: egui::Pos2) -> f32 {
    let dx = (rect.left() - point.x).max(point.x - rect.right()).max(0.0);
    let dy = (rect.top() - point.y).max(point.y - rect.bottom()).max(0.0);
    dx * dx + dy * dy
}

/// The run whose text covers `at`, or the next one after it.
fn run_of(drawn: &[Drawn], at: usize) -> Option<&Drawn> {
    drawn
        .iter()
        .find(|run| run.run.source.start <= at && at <= run.run.source.end)
        .or_else(|| drawn.iter().find(|run| run.run.source.start >= at))
        .or_else(|| drawn.last())
}

/// Which character of the run `at` sits at.
fn index_of(source: &str, run: &Drawn, at: usize) -> usize {
    let Some(text) = source.get(run.run.source.clone()) else { return 0 };
    let bytes = at.saturating_sub(run.run.source.start).min(text.len());
    text.get(..bytes).map_or(0, |seen| seen.chars().count())
}

/// The byte of the file a character of a run sits at.
fn byte_of(source: &str, run: &Drawn, index: usize) -> Option<usize> {
    select::byte_of_char(source, &run.run, index)
}

/// Where a character of a run sits on screen, as tall as its line.
pub(crate) fn at_char(run: &Drawn, index: usize) -> Option<egui::Rect> {
    let galley = run.galley.as_ref()?;
    // The galley answers with a zero-width rectangle — a position, not a mark — so the caret is
    // given a stroke of its own before it is moved onto the page.
    let rect = galley.pos_from_cursor(egui::text::CCursor::new(index));
    // As tall as the row the caret is on, not as the run: a code block is one run for many rows,
    // and a caret the height of the whole fence looks like a selection of the entire block.
    let size = egui::vec2(1.5, rect.height());
    Some(egui::Rect::from_min_size(rect.min, size).translate(run.rect.min.to_vec2()))
}

/// The caret's rectangle at a byte of the file, as tall as the line it sits on.
pub(crate) fn caret(drawn: &[Drawn], source: &str, at: usize) -> Option<egui::Rect> {
    let run = run_of(drawn, at)?;
    match run.galley.is_none() {
        true => Some(egui::Rect::from_min_size(run.rect.min, egui::vec2(1.5, run.rect.height()))),
        false => at_char(run, index_of(source, run, at)),
    }
}

/// The byte under a point, or the byte nearest to it when the point is off the text.
pub(crate) fn near(drawn: &[Drawn], source: &str, point: egui::Pos2) -> Option<usize> {
    let over = drawn.iter().filter(|run| run.rect.contains(point)).min_by(|left, right| {
        (left.rect.width() * left.rect.height())
            .total_cmp(&(right.rect.width() * right.rect.height()))
    });
    let run = match over {
        Some(run) => run,
        None => drawn
            .iter()
            .min_by(|left, right| gap(left.rect, point).total_cmp(&gap(right.rect, point)))?,
    };
    let inside = egui::pos2(
        point.x.clamp(run.rect.left(), run.rect.right()),
        point.y.clamp(run.rect.top(), run.rect.bottom()),
    );
    byte_of(source, run, run.char_at(inside))
}

/// The byte under a point, staying on the row the point is nearest.
///
/// `near` falls back to the closest run anywhere in the page, which turns a click in the margin
/// beside a quote into a caret at the top of the file. A press belongs to the line it lands
/// beside: pick the row first (smallest vertical distance), and only then the character along it.
pub(crate) fn near_row(drawn: &[Drawn], source: &str, point: egui::Pos2) -> Option<usize> {
    let run = row(drawn, point)?;
    let inside = egui::pos2(
        point.x.clamp(run.rect.left(), run.rect.right()),
        point.y.clamp(run.rect.top(), run.rect.bottom()),
    );
    byte_of(source, run, run.char_at(inside))
}

/// The run on the row a point is beside: the row is chosen by vertical distance, the run along it
/// by horizontal distance. Never another row, which is what `near` will do when off the text.
pub(crate) fn row(drawn: &[Drawn], point: egui::Pos2) -> Option<&Drawn> {
    let down = |rect: egui::Rect| {
        if point.y < rect.top() {
            rect.top() - point.y
        } else if point.y > rect.bottom() {
            point.y - rect.bottom()
        } else {
            0.0
        }
    };
    let nearest = drawn.iter().map(|run| down(run.rect)).fold(f32::INFINITY, f32::min);
    let row: Vec<&Drawn> = drawn.iter().filter(|run| down(run.rect) <= nearest + 0.5).collect();
    // A word inside a paragraph is drawn over the paragraph's own rectangle, so the run under the
    // point is the smallest one that holds it: a link's text answers before the whole line does.
    // A run without a layout cannot say which character sits under a point, so it never answers
    // for one: it would send every click along the line to the same byte.
    // The glyph boxes are ink-tight, so a press in the line's leading would fall through to the
    // nearest run sideways; a few points of slack keeps it on the run under the pointer.
    let slack = egui::vec2(2.0, 6.0);
    let under = row
        .iter()
        .filter(|run| run.galley.is_some() && run.rect.expand2(slack).contains(point))
        .min_by(|left, right| {
            (left.rect.width() * left.rect.height())
                .total_cmp(&(right.rect.width() * right.rect.height()))
        });
    if let Some(run) = under {
        return Some(run);
    }
    row.into_iter()
        .min_by(|left, right| cross(left.rect, point).total_cmp(&cross(right.rect, point)))
}

/// How far sideways a point is from a rectangle: the tie-breaker inside one row.
fn cross(rect: egui::Rect, point: egui::Pos2) -> f32 {
    (rect.left() - point.x).max(point.x - rect.right()).max(0.0)
}

/// The byte one character to the left.
pub(crate) fn left(source: &str, at: usize) -> usize {
    source[..at.min(source.len())].char_indices().last().map_or(0, |(index, _)| index)
}

/// The byte one character to the right.
pub(crate) fn right(source: &str, at: usize) -> usize {
    let at = at.min(source.len());
    source[at..].chars().next().map_or(at, |ch| at + ch.len_utf8())
}

/// The character of a laid-out run at `x` on one of its rows.
fn at_row(galley: &egui::Galley, row: usize, x: f32) -> Option<usize> {
    let mut start = 0;
    for (index, placed) in galley.rows.iter().enumerate() {
        if index == row {
            return Some(start + placed.row.char_at(x - placed.pos.x).0);
        }
        start +=
            placed.row.char_count_excluding_newline().0 + usize::from(placed.ends_with_newline);
    }
    None
}

/// Which row of a laid-out run a y inside it falls on.
fn row_of(galley: &egui::Galley, y: f32) -> Option<usize> {
    galley
        .rows
        .iter()
        .position(|placed| y >= placed.pos.y && y <= placed.pos.y + placed.row.height())
}

/// The byte a line up from the caret, keeping the column as well as the page allows.
pub(crate) fn above(drawn: &[Drawn], source: &str, at: usize) -> Option<usize> {
    let rect = caret(drawn, source, at)?;
    let run = run_of(drawn, at)?;
    let x = rect.center().x - run.rect.min.x;
    if let Some(galley) = run.galley.as_ref()
        && let Some(row) = row_of(galley, rect.center().y - run.rect.min.y)
        && row > 0
    {
        return at_row(galley, row - 1, x).and_then(|index| byte_of(source, run, index));
    }
    let target = drawn
        .iter()
        .filter(|other| other.rect.bottom() <= run.rect.top() + 0.5)
        .max_by(|left, right| left.rect.bottom().total_cmp(&right.rect.bottom()))?;
    near(drawn, source, egui::pos2(rect.center().x, target.rect.center().y))
}

/// The byte a line down from the caret, keeping the column as well as the page allows.
pub(crate) fn below(drawn: &[Drawn], source: &str, at: usize) -> Option<usize> {
    let rect = caret(drawn, source, at)?;
    let run = run_of(drawn, at)?;
    let x = rect.center().x - run.rect.min.x;
    if let Some(galley) = run.galley.as_ref()
        && let Some(row) = row_of(galley, rect.center().y - run.rect.min.y)
        && row + 1 < galley.rows.len()
    {
        return at_row(galley, row + 1, x).and_then(|index| byte_of(source, run, index));
    }
    let target = drawn
        .iter()
        .filter(|other| other.rect.top() >= run.rect.bottom() - 0.5)
        .min_by(|left, right| left.rect.top().total_cmp(&right.rect.top()))?;
    near(drawn, source, egui::pos2(rect.center().x, target.rect.center().y))
}

/// The runs that share the line `at` sits on, left to right.
fn line_runs<'a>(drawn: &'a [Drawn], source: &str, at: usize) -> Vec<&'a Drawn> {
    let Some(caret) = caret(drawn, source, at) else { return Vec::new() };
    let top = caret.top();
    let height = caret.height().max(1.0);
    let mut line: Vec<&Drawn> = drawn
        .iter()
        .filter(|run| (run.rect.top() - top).abs() < height.min(run.rect.height()) * 0.6)
        .collect();
    line.sort_by(|left, right| left.rect.left().total_cmp(&right.rect.left()));
    line
}

/// The start of the line the caret is on.
pub(crate) fn line_start(drawn: &[Drawn], source: &str, at: usize) -> Option<usize> {
    let line = line_runs(drawn, source, at);
    let first = line.first()?;
    byte_of(source, first, 0)
}

/// The end of the line the caret is on.
pub(crate) fn line_end(drawn: &[Drawn], source: &str, at: usize) -> Option<usize> {
    let line = line_runs(drawn, source, at);
    let last = line.last()?;
    Some(last.run.source.end)
}

/// What kind of character a word is made of: letters and digits keep together, everything else
/// stands alone. A Chinese sentence is one word, the way it is in a text editor's own word jump.
fn class(ch: char) -> u8 {
    match ch {
        ch if ch.is_alphanumeric() || ch == '_' => 0,
        ch if ch.is_whitespace() => 1,
        _ => 2,
    }
}

/// The word under a point, for a double click.
pub(crate) fn word_at(drawn: &[Drawn], source: &str, point: egui::Pos2) -> Option<Range<usize>> {
    let at = near(drawn, source, point)?;
    let run = run_of(drawn, at)?;
    let span = run.run.source.clone();
    let text = source.get(span.clone())?;
    let local = at.saturating_sub(span.start).min(text.len());
    let mut start = local;
    let mut end = local;
    let mut start_class = None;
    for (offset, ch) in text[..local].char_indices().rev() {
        let kind = class(ch);
        let kind = *start_class.get_or_insert(kind);
        if kind != class(ch) {
            break;
        }
        start = offset;
    }
    for (offset, ch) in text[local..].char_indices() {
        let kind = start_class.unwrap_or_else(|| class(ch));
        if kind != class(ch) {
            break;
        }
        end = local + offset + ch.len_utf8();
    }
    (start < end).then(|| span.start + start..span.start + end)
}

/// The run under a point, for a triple click: the page has no line of its own to take, so the
/// whole visible run is the unit a third click selects.
pub(crate) fn run_at(drawn: &[Drawn], source: &str, point: egui::Pos2) -> Option<Range<usize>> {
    let at = near(drawn, source, point)?;
    run_of(drawn, at).map(|run| run.run.source.clone())
}

/// The rectangles a selection covers, one per line of the text it touches.
pub(crate) fn bands(drawn: &[Drawn], source: &str, selection: Range<usize>) -> Vec<egui::Rect> {
    let mut rects = Vec::new();
    for run in drawn {
        let covered = select::visible(source, selection.clone(), std::slice::from_ref(&run.run));
        let Some(chars) = covered.into_iter().next() else { continue };
        match run.galley.as_ref() {
            None => rects.push(run.rect),
            Some(galley) => rows_of(run, galley, chars, &mut rects),
        }
    }
    rects
}

/// The part of one run's character range that each of its lines covers.
fn rows_of(run: &Drawn, galley: &egui::Galley, chars: Range<usize>, out: &mut Vec<egui::Rect>) {
    let mut start = 0;
    for placed in &galley.rows {
        let count = placed.char_count_excluding_newline().0;
        let (from, to) = (chars.start.max(start), chars.end.min(start + count));
        if from < to {
            let left = placed.row.x_offset(egui::text::CharIndex(from - start));
            let right = placed.row.x_offset(egui::text::CharIndex(to - start));
            let top = run.rect.min.y + placed.pos.y;
            // A band a hair taller than the glyphs reads as a selection and not as a rule.
            out.push(egui::Rect::from_min_max(
                egui::pos2(run.rect.min.x + placed.pos.x + left, top - 1.0),
                egui::pos2(run.rect.min.x + placed.pos.x + right, top + placed.row.height() + 1.0),
            ));
        }
        start += count + usize::from(placed.ends_with_newline);
    }
}

/// Paint the page's own cursor: the band behind a selection, then the caret at its head.
pub(crate) fn paint(
    painter: &egui::Painter, drawn: &[Drawn], source: &str, selection: Range<usize>,
    palette: &crate::theme::Palette, caret_shown: bool,
) {
    // A picture is a widget: a band under it would be hidden by the picture itself, so a selected
    // picture is outlined over the top instead. Pictures alone: a quote's anchor and a fence's
    // language row have no galley either, and they span the column, so outlining them drew a rule.
    for run in drawn.iter().filter(|run| run.run.picture.is_some()) {
        let covered =
            selection.start <= run.run.source.start && run.run.source.end <= selection.end;
        if covered {
            painter.rect_stroke(
                run.rect.expand(1.0),
                2.0,
                egui::Stroke::new(1.5, palette.accent),
                egui::StrokeKind::Inside,
            );
        }
    }
    if caret_shown && let Some(rect) = caret(drawn, source, selection.end.max(selection.start)) {
        painter.rect_filled(rect, 0.0, palette.accent);
    }
}

/// Lay the selection under the text, which is where a reader expects to find it.
///
/// Painting it after the runs put a flat band on top of the words: the selection hid exactly what
/// it was selecting. The rectangles come from the previous frame, so this is drawn before the
/// runs of this one and the glyphs land on top.
pub(crate) fn underlay(
    painter: &egui::Painter, drawn: &[Drawn], source: &str, selection: Range<usize>,
    palette: &crate::theme::Palette,
) {
    for rect in bands(drawn, source, selection) {
        painter.rect_filled(rect, 2.0, palette.selection);
    }
}

#[cfg(test)]
#[path = "caret_tests.rs"]
mod tests;
