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
/// Does this step write to the document? Those are the steps hx wraps in ONE transaction, so one
/// `u` takes the whole command back — `ms(`, a multi-cursor `d`, `J` and the case verbs all make
/// several `replace_range` calls, and zed records each of them as its own history entry unless a
/// session is open. That split is what made `u` look random: one command needed two presses.
fn writes(step: &Step) -> bool {
    matches!(
        step,
        Step::Delete
            | Step::Change
            | Step::Replace
            | Step::ReplaceChar(_)
            | Step::SwitchCase
            | Step::ToLower
            | Step::UpperCase
            | Step::Paste { .. }
            | Step::Insert(_)
            | Step::Join
            | Step::Trim
            | Step::JoinSelections
            | Step::DeleteNoyank
            | Step::ChangeNoyank
            | Step::RotateForward
            | Step::RotateBackward
            | Step::AlignSelections
    )
}

pub(crate) fn apply(doc: &mut Doc, step: Step, helix: &mut Helix, paste: &[String]) -> Done {
    // One command, one history entry. Finite commands run inside the document tool's own
    // command scope; only steps that enter insert mode keep a session open across keys until
    // `Esc` closes it, which is what makes `c…Esc` a single step.
    if writes(&step) && !enters_insert_mode(&step) {
        return doc.command(|doc| dispatch(doc, step, helix, paste));
    }
    let batched = writes(&step);
    if batched {
        doc.begin_session();
    }
    let done = dispatch(doc, step, helix, paste);
    if batched && !done.insert {
        doc.end_session();
    }
    done
}

/// Steps whose undo session has to outlive this call because insert mode continues after it.
fn enters_insert_mode(step: &Step) -> bool {
    matches!(step, Step::Insert(_) | Step::Change | Step::ChangeNoyank)
}

fn dispatch(doc: &mut Doc, step: Step, helix: &mut Helix, paste: &[String]) -> Done {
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
        | Step::RotateSelections { .. }
        | Step::RotateForward
        | Step::RotateBackward => {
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
    merge_overlapping(helix);
    super::helix_apply::sync(doc, helix.range);
}

/// hx's `Selection::normalize`: sort the ranges and merge the ones that overlap.
///
/// `Range::overlaps` is `from() == other.from() || (to() > other.from() && other.to() > from())`,
/// and `merge` unions them, so a selection appended twice collapses back to one. Without this a
/// command that appends (`n` in select mode, `C`) can leave two ranges over the same bytes, and the
/// next edit lands twice — which reads as the text being rewritten at random.
pub(crate) fn merge_overlapping(helix: &mut Helix) {
    if helix.others.is_empty() {
        return;
    }
    let mut all: Vec<(bool, Range)> = helix.others.iter().map(|range| (false, *range)).collect();
    all.push((true, helix.range));
    all.sort_by_key(|(_, range)| range.from());
    let mut kept: Vec<(bool, Range)> = Vec::with_capacity(all.len());
    for (is_primary, range) in all {
        if let Some((last_primary, last)) = kept.last_mut()
            && overlaps(*last, range)
        {
            *last = if last.anchor > last.head && range.anchor > range.head {
                // Two backward ranges merge to their intersection, as hx's `merge` does.
                Range::new(last.anchor.max(range.anchor), last.head.min(range.head))
            } else {
                Range::new(last.from().min(range.from()), last.to().max(range.to()))
            };
            *last_primary = *last_primary || is_primary;
            continue;
        }
        kept.push((is_primary, range));
    }
    let at = kept.iter().position(|(is_primary, _)| *is_primary).unwrap_or(kept.len() - 1);
    let (_, primary) = kept.remove(at);
    helix.range = primary;
    helix.others = kept.into_iter().map(|(_, range)| range).collect();
}

/// hx's `Range::overlaps`.
fn overlaps(a: Range, b: Range) -> bool {
    a.from() == b.from() || (a.to() > b.from() && b.to() > a.from())
}

/// The same range one line down (or up), clamped to the line's length.
fn shift(doc: &Doc, range: Range, forward: bool) -> Option<Range> {
    let (row, _) = doc.line_col(range.from());
    let width = |row: usize| doc.line_col(doc.index_of(row, usize::MAX)).1;
    let needed = doc.line_col(range.anchor).1.max(doc.line_col(range.head).1);
    let mut target = if forward { row + 1 } else { row.checked_sub(1)? };
    // hx slides the copy past every line too short to hold its column: `ll C` on
    // "abcdef\nX\nghijkl" puts the second cursor on the third line, because `X` has no column 2.
    while !range.linewise && target < doc.line_count() && width(target) <= needed {
        if forward {
            target += 1;
        } else {
            target = target.checked_sub(1)?;
        }
    }
    // A copy has to land on a real line: running off the end of the buffer makes no selection.
    if target >= doc.line_count() {
        return None;
    }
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
    let mut results: Vec<(bool, Range, Vec<String>, i64)> = Vec::new();
    for (primary, range, index) in all {
        helix.range = range;
        let text = paste.get(index).cloned().or_else(|| last.clone()).unwrap_or_default();
        let before = doc.len();
        let done = helix_apply::apply(doc, step, helix, Some(&text));
        // The edits ran bottom up, so a range below an edit keeps its place; the shifts that a
        // lower edit hands it are added when the results are put back in document order. The
        // bytes an edit added or took away are the document's change, not the selection's width:
        // `w` moves a range without writing anything.
        let delta = doc.len() as i64 - before as i64;
        results.push((primary, helix.range, done.yanked, delta));
        merged.changed |= done.changed;
        merged.insert |= done.insert;
        merged.tab = merged.tab.or(done.tab);
    }
    // The edits ran bottom up; their positions have to be put back in document order, and every
    // selection below an edit moved by the bytes that edit added or took away.
    results.sort_by_key(|(_, range, _, _)| range.from());
    let mut shift = 0i64;
    let mut placed: Vec<(bool, Range)> = Vec::with_capacity(results.len());
    for (primary, range, _, delta) in &results {
        let from = (range.from() as i64 + shift).max(0) as usize;
        let to = (range.to() as i64 + shift).max(from as i64) as usize;
        placed.push((*primary, Range::new(from, to)));
        shift += delta;
    }
    merged.yanked = results.iter().flat_map(|(_, _, yanked, _)| yanked.clone()).collect();
    helix.others = placed.iter().filter(|(primary, _)| !primary).map(|(_, range)| *range).collect();
    if let Some((_, primary)) = placed.iter().find(|(primary, _)| *primary) {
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

/// Where the primary sits among the selections, counted the way hx's status line counts it.
///
/// hx keeps one sorted `Selection` with a `primary_index`, so `2/3 sels` means the primary is the
/// second of three in document order. This port keeps the primary apart from `others`, so the
/// position has to be found by sorting both back together (`CC` puts the primary last, `,` leaves
/// it wherever it happened to be).
pub(crate) fn selection_positions(ctx: &egui::Context) -> (usize, usize) {
    let Some(state) = ctx.data(|data| data.get_temp::<Helix>(super::helix_run::state_id())) else {
        return (1, 1);
    };
    let total = selection_count(ctx);
    let primary = state.range;
    let mut all = state.others;
    all.push(primary);
    all.sort_by_key(|range| range.from());
    let index = all.iter().position(|range| *range == primary).unwrap_or(0);
    (index + 1, total)
}
