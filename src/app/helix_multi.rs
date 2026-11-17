//! Running one step on every selection.
//!
//! hx keeps a `Selection` of ranges; this port keeps the primary range in [`Helix`] and the rest
//! in [`Helix::others`], which is why `C` copies onto the next line and `d` then acts at each of
//! them. The ranges are applied from the bottom of the document up, so an edit above never moves a
//! range that still has to be applied.
use super::doc::Doc;
use super::helix::{Helix, Range, Step};
use super::helix_apply::{self, Done};

pub(crate) fn apply(doc: &mut Doc, step: Step, helix: &mut Helix, clipboard: Option<&str>) -> Done {
    match step {
        Step::CopyOnNextLine => {
            copy_onto_next_line(doc, helix);
            Done::default()
        }
        Step::KeepPrimary => {
            helix.others.clear();
            Done::default()
        }
        _ if helix.others.is_empty() => helix_apply::apply(doc, step, helix, clipboard),
        _ => apply_to_each(doc, step, helix, clipboard),
    }
}

/// `C`: every selection gains a copy one line down, at the same columns.
fn copy_onto_next_line(doc: &Doc, helix: &mut Helix) {
    let mut all = vec![helix.range];
    all.extend(helix.others.iter().copied());
    for range in all {
        if let Some(copy) = shift_down(doc, range) {
            // A copy that lands where a selection already sits is dropped, which is what hx does:
            // pressing `C` twice on three lines gives three cursors, not four.
            if copy != helix.range && !helix.others.contains(&copy) {
                helix.others.push(copy);
            }
        }
    }
}

/// The same range on the line below, clamped to the line's length.
fn shift_down(doc: &Doc, range: Range) -> Option<Range> {
    let (row, _) = doc.line_col(range.from());
    let next = doc.index_of(row + 1, 0);
    if doc.line_col(next).0 == row {
        return None;
    }
    let column = |at: usize| {
        let (_, col) = doc.line_col(at);
        doc.index_of(row + 1, col)
    };
    Some(Range::new(column(range.anchor), column(range.head)))
}

fn apply_to_each(doc: &mut Doc, step: Step, helix: &mut Helix, clipboard: Option<&str>) -> Done {
    let mut all: Vec<(bool, Range)> = helix.others.drain(..).map(|range| (false, range)).collect();
    all.push((true, helix.range));
    // Bottom up: a deletion below never shifts a range above it.
    all.sort_by_key(|(_, range)| std::cmp::Reverse(range.from()));
    let mut merged = Done::default();
    let mut results: Vec<(bool, Range)> = Vec::new();
    for (primary, range) in all {
        helix.range = range;
        let done = helix_apply::apply(doc, step, helix, clipboard);
        results.push((primary, helix.range));
        merged.changed |= done.changed;
        merged.insert |= done.insert;
        merged.tab = merged.tab.or(done.tab);
        // hx yanks every selection it covers; this port keeps the primary one's text.
        if merged.yanked.is_none() {
            merged.yanked = done.yanked;
        }
    }
    helix.others =
        results.iter().filter(|(primary, _)| !primary).map(|(_, range)| *range).collect();
    helix.others.sort_by_key(|range| range.from());
    if let Some((_, primary)) = results.iter().find(|(primary, _)| *primary) {
        helix.range = *primary;
    }
    helix_apply::sync(doc, helix.range);
    merged
}

#[cfg(test)]
#[path = "helix_multi_tests.rs"]
mod tests;
