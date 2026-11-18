//! Running one step on every selection.
//!
//! hx keeps a `Selection` of ranges; this port keeps the primary range in [`Helix`] and the rest
//! in [`Helix::others`], which is why `C` copies onto the next line and `d` then acts at each of
//! them. The ranges are applied from the bottom of the document up, so an edit above never moves a
//! range that still has to be applied.
use super::doc::Doc;
use super::helix::{Helix, Range, Step};
use super::helix_apply::{self, Done};

/// `paste` holds one value per selection, the way hx's `paste_impl` walks its values: the last one
/// repeats when the selections outnumber them.
pub(crate) fn apply(doc: &mut Doc, step: Step, helix: &mut Helix, paste: &[String]) -> Done {
    match step {
        Step::CopyOnNextLine { count } | Step::CopyOnPrevLine { count } => {
            // hx reads the count as "this many times": `4C` on a line gives five cursors, and
            // four presses of `C` give the same five.
            for _ in 0..count.max(1) {
                let forward = matches!(step, Step::CopyOnNextLine { .. });
                copy_onto_line(doc, helix, forward);
            }
            Done::default()
        }
        Step::KeepPrimary => {
            helix.others.clear();
            Done::default()
        }
        // `%` is `select_all`: hx sets one selection over the file, so the cursors before it go.
        Step::SelectAll => {
            helix.others.clear();
            helix_apply::apply(doc, step, helix, None)
        }
        // The shape verbs change which ranges are selected; `&` also pads the text.
        Step::FlipSelections
        | Step::ForwardSelections
        | Step::RemovePrimary
        | Step::MergeSelections
        | Step::MergeConsecutive
        | Step::ShrinkToLineBounds
        | Step::AlignSelections
        | Step::RotateSelections { .. } => {
            let note = super::helix_shape::apply(doc, step, helix);
            Done { note, ..Done::default() }
        }
        _ if helix.others.is_empty() => {
            helix_apply::apply(doc, step, helix, paste.first().map(String::as_str))
        }
        _ => apply_to_each(doc, step, helix, paste),
    }
}

/// `C` and `Alt-C`: every selection gains a copy one line down (or up) at the same columns.
///
/// hx sets `primary_index` at the primary range's own copy (`copy_selection_on_line`), so the
/// cursor steps down with the copy instead of staying where it was.
fn copy_onto_line(doc: &mut Doc, helix: &mut Helix, forward: bool) {
    let mut ranges = vec![helix.range];
    ranges.extend(helix.others.iter().copied());
    let mut added: Vec<Range> = Vec::new();
    let mut primary_copy = None;
    for range in ranges {
        let Some(copy) = shift(doc, range, forward) else {
            continue;
        };
        // A copy that lands where a selection already sits is dropped, which is what hx's
        // `normalize` leaves after `C` twice on three lines: three cursors, not four.
        if copy == helix.range || helix.others.contains(&copy) || added.contains(&copy) {
            continue;
        }
        if range == helix.range {
            primary_copy = Some(copy);
        }
        added.push(copy);
    }
    if let Some(copy) = primary_copy {
        helix.others.push(helix.range);
        helix.range = copy;
    }
    helix.others.extend(added.into_iter().filter(|range| *range != helix.range));
    super::helix_apply::sync(doc, helix.range);
}

/// The same range one line down (or up), clamped to the line's length.
fn shift(doc: &Doc, range: Range, forward: bool) -> Option<Range> {
    let (row, _) = doc.line_col(range.from());
    let target = if forward { row + 1 } else { row.checked_sub(1)? };
    let next = doc.index_of(target, 0);
    if doc.line_col(next).0 != target {
        return None;
    }
    let column = |at: usize| {
        let (_, col) = doc.line_col(at);
        doc.index_of(target, col)
    };
    Some(Range::new(column(range.anchor), column(range.head)))
}

fn apply_to_each(doc: &mut Doc, step: Step, helix: &mut Helix, paste: &[String]) -> Done {
    let primary = helix.range;
    let mut all: Vec<(bool, Range, usize)> =
        helix.others.drain(..).map(|range| (false, range, 0)).collect();
    all.push((true, primary, 0));
    // The values travel with the selections in document order, not in the bottom-up order the
    // edits run in.
    all.sort_by_key(|(_, range, _)| range.from());
    for (index, entry) in all.iter_mut().enumerate() {
        entry.2 = index;
    }
    // Bottom up: a deletion below never shifts a range above it.
    all.sort_by_key(|(_, range, _)| std::cmp::Reverse(range.from()));
    let last = paste.last().cloned();
    let mut merged = Done::default();
    let mut results: Vec<(bool, Range, Vec<String>)> = Vec::new();
    for (primary, range, index) in all {
        helix.range = range;
        let text = paste.get(index).cloned().or_else(|| last.clone()).unwrap_or_default();
        let done = helix_apply::apply(doc, step, helix, Some(&text));
        results.push((primary, helix.range, done.yanked));
        merged.changed |= done.changed;
        merged.insert |= done.insert;
        merged.tab = merged.tab.or(done.tab);
    }
    // The edits ran bottom up, but hx's register holds one value per selection in document order.
    results.sort_by_key(|(_, range, _)| range.from());
    merged.yanked = results.iter().flat_map(|(_, _, yanked)| yanked.clone()).collect();
    helix.others =
        results.iter().filter(|(primary, _, _)| !primary).map(|(_, range, _)| *range).collect();
    helix.others.sort_by_key(|range| range.from());
    if let Some((_, primary, _)) = results.iter().find(|(primary, _, _)| *primary) {
        helix.range = *primary;
    }
    helix_apply::sync(doc, helix.range);
    merged
}

#[cfg(test)]
#[path = "helix_multi_tests.rs"]
mod tests;

/// How many selections a command will act on: the primary plus the ones `C` and `s` added.
pub(crate) fn selection_count(ctx: &egui::Context) -> usize {
    ctx.data(|data| data.get_temp::<Helix>(super::helix_run::state_id()))
        .map_or(1, |state| 1 + state.others.len())
}

/// The selections after the primary one, for the pass that draws a block at each.
pub(crate) fn others(ctx: &egui::Context) -> Vec<Range> {
    ctx.data(|data| data.get_temp::<Helix>(super::helix_run::state_id()))
        .map(|state| state.others)
        .unwrap_or_default()
}
