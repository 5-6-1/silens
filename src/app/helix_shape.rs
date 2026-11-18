//! hx's selection-shape verbs: `A-;` flips, `A-:` makes forward, `A-,` drops the primary,
//! `A--` and `A-_` merge. None of them touches text; they only change which ranges are selected.
//!
//! hx keeps one sorted `Selection` with a `primary_index`; this port keeps the primary range in
//! [`Helix::range`] and the rest in [`Helix::others`], so every verb here rebuilds the pair from
//! the two sorted together and puts the primary back where hx would leave it.

use super::doc::Doc;
use super::helix::{Helix, Range, Step};

/// The primary and the rest, sorted the way hx's `Selection` holds them.
fn sorted(helix: &Helix) -> (Vec<Range>, usize) {
    let mut all: Vec<(bool, Range)> = helix.others.iter().map(|range| (false, *range)).collect();
    all.push((true, helix.range));
    all.sort_by_key(|(_, range)| range.from());
    let primary = all.iter().position(|(primary, _)| *primary).unwrap_or(0);
    (all.into_iter().map(|(_, range)| range).collect(), primary)
}

/// Put a range list and its primary index back into the port's shape, with the caret on the
/// primary like hx's `set_selection`.
fn store(doc: &mut Doc, helix: &mut Helix, ranges: Vec<Range>, primary: usize) {
    let mut ranges = ranges;
    helix.range = ranges.remove(primary.min(ranges.len() - 1));
    helix.others = ranges;
    helix.others.sort_by_key(|range| range.from());
    super::helix_apply::sync(doc, helix.range);
}

/// `A-;` flips every range, so a backwards selection becomes a forwards one and back.
fn flip(doc: &mut Doc, helix: &mut Helix) {
    let (mut ranges, primary) = sorted(helix);
    for range in &mut ranges {
        *range = flipped(*range);
    }
    let flipped_primary = ranges[primary];
    let sorted_primary =
        ranges.iter().position(|range| *range == flipped_primary).unwrap_or(primary);
    store(doc, helix, ranges, sorted_primary);
}

fn flipped(range: Range) -> Range {
    Range::new(range.head, range.anchor)
}

/// `A-:` leaves every range pointing forward.
fn forward(doc: &mut Doc, helix: &mut Helix) {
    let (mut ranges, primary) = sorted(helix);
    for range in &mut ranges {
        if range.head < range.anchor {
            *range = flipped(*range);
        }
    }
    store(doc, helix, ranges, primary);
}

/// `A-,` drops the primary selection; hx refuses to drop the last one.
fn remove_primary(doc: &mut Doc, helix: &mut Helix) -> Option<&'static str> {
    if helix.others.is_empty() {
        return Some("no selections remaining");
    }
    // `hx` removes the range and lets the next one take its place; the list is sorted here, so
    // the primary's successor in sorted order is the one that becomes primary.
    let (ranges, primary) = sorted(helix);
    let mut rest = ranges;
    rest.remove(primary);
    let next = primary.min(rest.len() - 1);
    store(doc, helix, rest, next);
    None
}

/// `A--` merges every selection into the one range that spans them all.
fn merge_all(doc: &mut Doc, helix: &mut Helix) {
    let (ranges, _) = sorted(helix);
    let first = ranges[0];
    let last = ranges[ranges.len() - 1];
    store(doc, helix, vec![Range::new(first.from(), last.to())], 0);
}

/// `A-_` merges only the selections that touch each other.
fn merge_consecutive(doc: &mut Doc, helix: &mut Helix) {
    let (ranges, primary) = sorted(helix);
    let fresh = ranges[primary];
    let mut merged: Vec<Range> = Vec::new();
    for range in ranges {
        match merged.last_mut() {
            Some(previous) if previous.to() == range.from() => {
                *previous = Range::new(previous.from(), range.to());
            }
            _ => merged.push(range),
        }
    }
    let next = merged.iter().position(|range| range.to() >= fresh.to()).unwrap_or(0);
    store(doc, helix, merged, next);
}

/// `A-x` pulls a selection out to the bounds of the lines it covers; a selection that sits inside
/// one line is left alone, which is what `shrink_to_line_bounds` does.
fn shrink_to_line_bounds(doc: &mut Doc, helix: &mut Helix) {
    let (ranges, primary) = sorted(helix);
    let mut out: Vec<Range> = Vec::with_capacity(ranges.len());
    for range in ranges {
        let (first, _) = doc.line_col(range.from());
        let (last, _) = doc.line_col(range.to());
        if first == last {
            out.push(range);
            continue;
        }
        // A selection that starts mid-line loses that partial line, and one that ends mid-line
        // keeps the line break before the last row — the same two adjustments as hx.
        let mut start = doc.index_of(first, 0);
        if start != range.from() {
            start = doc.index_of(first + 1, 0);
        }
        let mut end =
            if last + 1 < doc.line_count() { doc.index_of(last + 1, 0) } else { doc.len() };
        if end != range.to() {
            end = doc.index_of(last, 0);
        }
        let backwards = range.head < range.anchor;
        out.push(if backwards { Range::new(end, start) } else { Range::new(start, end) });
    }
    store(doc, helix, out, primary);
}

/// `A-(` and `A-)` hand each selection the text of its neighbour: forward means every selection
/// takes the next one's text and the last takes the first's, which is hx's `rotate_right(1)` over
/// the fragment list. The selections keep their places and grow or shrink to fit what they hold,
/// so the ranges are rebuilt after the write.
fn rotate(doc: &mut Doc, helix: &mut Helix, forward: bool) {
    let (ranges, primary) = sorted(helix);
    if ranges.len() < 2 {
        return;
    }
    let texts: Vec<String> = ranges
        .iter()
        .map(|range| {
            let (from, to) = range.min_width_1(doc);
            doc.bytes_in(from, to)
        })
        .collect();
    let bytes: Vec<usize> = texts.iter().map(String::len).collect();
    let mut order: Vec<usize> = (0..texts.len()).collect();
    // hx's ) moves each selection's contents forward: the first takes what the second had.
    if forward {
        order.rotate_left(1);
    } else {
        order.rotate_right(1);
    }
    // Write from the end so an earlier selection's offset is still the one it had.
    for (index, range) in ranges.iter().enumerate().rev() {
        doc.replace_range(range.from(), range.to(), &texts[order[index]]);
    }
    // Selection `index` now holds `order[index]`'s text and is that many bytes wide.
    let rebuilt: Vec<Range> = ranges
        .iter()
        .enumerate()
        .map(|(index, range)| Range::new(range.from(), range.from() + bytes[order[index]]))
        .collect();
    store(doc, helix, rebuilt, primary);
}

/// Run one of the five verbs. `Some` carries the message hx puts on its prompt row.
pub(crate) fn apply(doc: &mut Doc, step: Step, helix: &mut Helix) -> Option<&'static str> {
    match step {
        Step::FlipSelections => flip(doc, helix),
        Step::ForwardSelections => forward(doc, helix),
        Step::RemovePrimary => return remove_primary(doc, helix),
        Step::MergeSelections => merge_all(doc, helix),
        Step::MergeConsecutive => merge_consecutive(doc, helix),
        Step::ShrinkToLineBounds => shrink_to_line_bounds(doc, helix),
        Step::RotateForward => rotate(doc, helix, true),
        Step::RotateBackward => rotate(doc, helix, false),
        Step::AlignSelections => return align(doc, helix),
        Step::RotateSelections { forward, count } => rotate_order(doc, helix, forward, count),
        _ => {}
    }
    None
}

#[cfg(test)]
#[path = "helix_shape_tests.rs"]
mod tests;

/// `&`: pad each column of selections so their heads line up. hx's `align_selections` refuses a
/// selection that spans rows, measures the head's column (tabs expanded there, measured here as
/// the byte column inside the row), and inserts spaces at the selection's start.
fn align(doc: &mut Doc, helix: &mut Helix) -> Option<&'static str> {
    let primary = helix.range;
    let mut ranges: Vec<Range> =
        std::iter::once(primary).chain(helix.others.iter().copied()).collect();
    ranges.sort_by_key(|range| range.from());
    let mut columns: Vec<Vec<(usize, usize)>> = Vec::new();
    let mut last_row = usize::MAX;
    let mut column = 0;
    for range in &ranges {
        let (head_row, head_col) = doc.line_col(range.cursor(doc));
        let (anchor_row, _) = doc.line_col(range.anchor);
        if head_row != anchor_row {
            return Some("align cannot work with multi line selections");
        }
        column = if head_row == last_row { column + 1 } else { 0 };
        if column == columns.len() {
            columns.push(Vec::new());
        }
        columns[column].push((range.from(), head_col));
        last_row = head_row;
    }
    let mut inserts: Vec<(usize, usize)> = Vec::new();
    for group in &columns {
        let mut offsets = vec![0usize; group.len()];
        let widest =
            group.iter().enumerate().map(|(row, (_, col))| col + offsets[row]).max().unwrap_or(0);
        for (row, (at, col)) in group.iter().enumerate() {
            let width = widest.saturating_sub(col + offsets[row]);
            if width == 0 {
                continue;
            }
            offsets[row] += width;
            inserts.push((*at, width));
        }
    }
    if inserts.is_empty() {
        return None;
    }
    let shift = |at: usize| {
        at + inserts.iter().filter(|(pos, _)| *pos <= at).map(|(_, width)| *width).sum::<usize>()
    };
    let moved: Vec<(Range, Range)> = ranges
        .iter()
        .map(|range| (*range, Range::new(shift(range.anchor), shift(range.head))))
        .collect();
    for (at, width) in inserts.iter().rev() {
        doc.replace_range(*at, *at, &" ".repeat(*width));
    }
    let (primary_range, others) = moved
        .iter()
        .find(|(from, _)| *from == primary)
        .map(|(_, to)| {
            (*to, moved.iter().filter(|(from, _)| *from != primary).map(|(_, to)| *to).collect())
        })
        .unwrap_or((Range::point(0), Vec::new()));
    helix.range = primary_range;
    helix.others = others;
    helix.set_mode(super::helix::Mode::Normal);
    super::helix_apply::sync(doc, helix.range);
    None
}

/// `(` and `)`: hand the primary role to another selection. hx's `rotate_selections` only moves
/// `primary_index` — forward is `(index + count) % len`, backward adds `len - count % len`.
fn rotate_order(doc: &mut Doc, helix: &mut Helix, forward: bool, count: usize) {
    let (ranges, index) = sorted(helix);
    let len = ranges.len();
    if len < 2 {
        return;
    }
    let count = count % len;
    let next =
        if forward { (index + count) % len } else { (index + len.saturating_sub(count)) % len };
    let primary = ranges[next];
    helix.range = primary;
    helix.others =
        ranges.iter().enumerate().filter(|(at, _)| *at != next).map(|(_, range)| *range).collect();
    super::helix_apply::sync(doc, primary);
}
