//! Cursors beyond the one the buffer owns, for editing without hx.
//!
//! hx keeps its extra selections in the translator's own state, which only exists while hx is on.
//! The ordinary key table needs the same ability — rename one identifier in six places, say — so
//! those ranges live here instead, and the drawing side reads them beside hx's. `Ctrl-d` takes the
//! next occurrence of what is selected, `Ctrl-click` puts a cursor where the reader points, `Esc`
//! folds them back into one.
//!
//! The edits walk the cursors from the bottom of the file up, the way `helix_insert` does: an edit
//! below never moves a cursor above it, so every landing is recorded at the offset the cursor had
//! when it was served, and the bytes written above are added back at the end.

use super::doc::Doc;
use super::helix::Range;
use egui::Context;

fn id() -> egui::Id {
    egui::Id::unique("silens/multi-cursors")
}

/// Bytes one search may read looking for the next occurrence. A 500 MB file would otherwise be
/// walked here, on the frame that pressed the key.
const SEARCH_BUDGET: usize = 8_000_000;

/// The extra ranges this frame draws.
pub(crate) fn extras(ctx: &Context) -> Vec<Range> {
    ctx.data(|data| data.get_temp::<Vec<Range>>(id()).unwrap_or_default())
}

fn write(ctx: &Context, mut all: Vec<Range>) {
    all.sort_by_key(Range::from);
    ctx.data_mut(|data| data.insert_temp(id(), all));
}

/// Publish a set of ranges as extra selections.
///
/// Language-driven edits such as rename replace the reader's current cursors with every
/// occurrence the server selected, then use the ordinary multi-cursor path to type at them.
pub(crate) fn show(ctx: &Context, ranges: Vec<Range>) {
    write(ctx, ranges);
}

pub(crate) fn clear(ctx: &Context) {
    ctx.data_mut(|data| data.remove::<Vec<Range>>(id()));
}

/// Called each frame with whether this tab can hold extra cursors at all: hx keeps its own, so the
/// ordinary table's set is emptied whenever the tab is not a plain editable body.
pub(crate) fn publish(ctx: &Context, available: bool) {
    if !available {
        clear(ctx);
    }
}

/// A cursor at `at`; asking for the same one again takes it away.
#[cfg(test)]
pub(crate) fn toggle(ctx: &Context, at: usize) {
    let mut all = extras(ctx);
    match all.iter().position(|range| range.from() == at && range.to() == at) {
        Some(index) => {
            all.remove(index);
        }
        None => all.push(Range::point(at)),
    }
    write(ctx, all);
}

fn add(ctx: &Context, range: Range) {
    let mut all = extras(ctx);
    let known = all.iter().any(|other| other.from() == range.from() && other.to() == range.to());
    if !known {
        all.push(range);
    }
    write(ctx, all);
}

/// The range the buffer itself keeps: its selection, or its caret.
fn primary(doc: &Doc) -> Range {
    match doc.selection() {
        Some((from, to)) => Range::new(from, to),
        None => Range::point(doc.caret()),
    }
}

/// `Ctrl-d`: select the word under the caret, then the next occurrence of what is selected.
pub(crate) fn select_next(ctx: &Context, doc: &mut Doc) {
    let here = primary(doc);
    if here.is_empty() {
        if let Some((from, to)) = doc.word_at(doc.caret()) {
            doc.move_caret(from, false);
            doc.move_caret(to, true);
        }
        return;
    }
    let needle = doc.bytes_in(here.from(), here.to());
    if needle.is_empty() {
        return;
    }
    let last = extras(ctx).iter().map(Range::to).max().unwrap_or(here.to());
    let found =
        doc.find_within(&needle, true, SEARCH_BUDGET).into_iter().find(|(from, _)| *from >= last);
    if let Some((from, to)) = found {
        add(ctx, Range::new(from, to));
    }
}

/// Run one edit per cursor, bottom up, and return where each edit left its cursor in document
/// order. Edits below never move a cursor above them, so earlier results keep their offsets until
/// the shifts from edits above are added back at the end.
fn serve(
    doc: &mut Doc, pairs: &[(usize, usize)],
    mut edit: impl FnMut(&mut Doc, usize, usize, usize) -> Option<(usize, usize)>,
) -> Option<Vec<Range>> {
    let mut raw = vec![(0usize, 0i64); pairs.len()];
    for index in (0..pairs.len()).rev() {
        let (from, to) = pairs[index];
        // The length change is the shift every cursor above this edit inherits. Measure it from
        // the document itself: Backspace and Delete on a point remove a character beside the
        // pair, not inside `from..to`.
        let len_before = doc.len() as i64;
        let (start, inserted) = edit(doc, from, to, index)?;
        raw[index] = (start + inserted, doc.len() as i64 - len_before);
    }
    let mut landed = Vec::with_capacity(pairs.len());
    let mut shift = 0i64;
    for (here, delta) in &raw {
        landed.push(Range::point((*here as i64 + shift).max(0) as usize));
        shift += delta;
    }
    Some(landed)
}

/// Run one edit per cursor, bottom up, and put every cursor back where its edit left it.
fn each(
    ctx: &Context, doc: &mut Doc,
    mut edit: impl FnMut(&mut Doc, usize, usize) -> Option<(usize, usize)>,
) -> bool {
    each_any(ctx, doc, false, &mut edit)
}

/// The same walk when the caller also owns the primary selection and there may be no extras.
fn each_any(
    ctx: &Context, doc: &mut Doc, allow_primary: bool,
    edit: &mut impl FnMut(&mut Doc, usize, usize) -> Option<(usize, usize)>,
) -> bool {
    let extras = extras(ctx);
    if extras.is_empty() && !allow_primary {
        return false;
    }
    let kept = primary(doc);
    let mut pairs: Vec<(usize, usize)> =
        extras.iter().map(|range| (range.from(), range.to())).collect();
    pairs.push((kept.from(), kept.to()));
    pairs.sort_unstable();
    pairs.dedup();
    let primary_index =
        pairs.iter().position(|pair| *pair == (kept.from(), kept.to())).unwrap_or(pairs.len() - 1);
    let Some(landed) = serve(doc, &pairs, |doc, from, to, _| edit(doc, from, to)) else {
        return false;
    };
    // The buffer's own caret is one of the pairs; the rest go back as extra points.
    let others: Vec<Range> = landed
        .iter()
        .enumerate()
        .filter(|(index, _)| *index != primary_index)
        .map(|(_, range)| *range)
        .collect();
    doc.move_caret(landed[primary_index].to().min(doc.len()), false);
    write(ctx, others);
    true
}

/// Replace every cursor range with its own text as one undoable command.
///
/// Language servers hand a rename or refactor back as ranges against one document snapshot. They
/// run through the same bottom-up cursor walk as typing at several cursors, but the positions
/// come from the server instead of [`extras`] and each may carry a different replacement. No extra
/// cursors are read or left behind: after the batch the caret rests after the first replacement.
pub(crate) fn replace_many(doc: &mut Doc, edits: &[(usize, usize, String)]) -> bool {
    let len = doc.len();
    let mut clean: Vec<(usize, usize, String)> = edits
        .iter()
        .filter_map(|(from, to, text)| {
            let start = (*from).min(len);
            let end = (*to).min(len).max(start);
            (start != end || !text.is_empty()).then(|| (start, end, text.clone()))
        })
        .collect();
    if clean.is_empty() {
        return false;
    }
    clean.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    if clean.windows(2).any(|pair| pair[0].1 > pair[1].0) {
        return false;
    }
    let pairs: Vec<(usize, usize)> = clean.iter().map(|(from, to, _)| (*from, *to)).collect();
    let opened = !doc.session_open();
    doc.session(true);
    let landed = serve(doc, &pairs, |doc, from, to, index| {
        let text = &clean[index].2;
        doc.replace_range(from, to, text);
        Some((from, text.len()))
    });
    if opened {
        doc.session(false);
    }
    let Some(landed) = landed else {
        return false;
    };
    if let Some(first) = landed.first() {
        doc.move_caret(first.to().min(doc.len()), false);
    }
    true
}

/// Type `text` at every cursor. `false` when there is only the one the buffer owns.
pub(crate) fn type_text(ctx: &Context, doc: &mut Doc, text: &str) -> bool {
    let text = text.to_owned();
    each(ctx, doc, |doc, from, to| {
        let from = from.min(doc.len());
        let to = to.min(doc.len()).max(from);
        doc.replace_range(from, to, &text);
        Some((from, text.len()))
    })
}

/// Type at every selection, including when the primary one is the only cursor.
pub(crate) fn type_text_all(ctx: &Context, doc: &mut Doc, text: &str) -> bool {
    let text = text.to_owned();
    each_any(ctx, doc, true, &mut |doc, from, to| {
        let from = from.min(doc.len());
        let to = to.min(doc.len()).max(from);
        doc.replace_range(from, to, &text);
        Some((from, text.len()))
    })
}

pub(crate) fn backspace(ctx: &Context, doc: &mut Doc) -> bool {
    each(ctx, doc, |doc, from, to| {
        if from < to {
            let from = from.min(doc.len());
            let to = to.min(doc.len());
            doc.replace_range(from, to, "");
            return Some((from, 0));
        }
        let at = from.min(doc.len());
        let start = doc.prev_char(at);
        if start == at {
            return Some((at, 0));
        }
        doc.replace_range(start, at, "");
        Some((start, 0))
    })
}

/// Backspace at every selection, including when the primary one is the only cursor.
pub(crate) fn backspace_all(ctx: &Context, doc: &mut Doc) -> bool {
    each_any(ctx, doc, true, &mut |doc, from, to| {
        if from < to {
            let from = from.min(doc.len());
            let to = to.min(doc.len());
            doc.replace_range(from, to, "");
            return Some((from, 0));
        }
        let at = from.min(doc.len());
        let start = doc.prev_char(at);
        if start == at {
            return Some((at, 0));
        }
        doc.replace_range(start, at, "");
        Some((start, 0))
    })
}

pub(crate) fn delete(ctx: &Context, doc: &mut Doc) -> bool {
    each(ctx, doc, |doc, from, to| {
        if from < to {
            let from = from.min(doc.len());
            let to = to.min(doc.len());
            doc.replace_range(from, to, "");
            return Some((from, 0));
        }
        let at = from.min(doc.len());
        let end = doc.next_char(at);
        if end == at {
            return Some((at, 0));
        }
        doc.replace_range(at, end, "");
        Some((at, 0))
    })
}

/// Delete forward at every selection, including the primary one on its own.
pub(crate) fn delete_all(ctx: &Context, doc: &mut Doc) -> bool {
    each_any(ctx, doc, true, &mut |doc, from, to| {
        if from < to {
            let from = from.min(doc.len());
            let to = to.min(doc.len());
            doc.replace_range(from, to, "");
            return Some((from, 0));
        }
        let at = from.min(doc.len());
        let end = doc.next_char(at);
        if end == at {
            return Some((at, 0));
        }
        doc.replace_range(at, end, "");
        Some((at, 0))
    })
}

pub(crate) fn enter(ctx: &Context, doc: &mut Doc) -> bool {
    each(ctx, doc, |doc, from, to| {
        let from = from.min(doc.len());
        let to = to.min(doc.len()).max(from);
        doc.replace_range(from, to, "\n");
        Some((from, 1))
    })
}

#[cfg(test)]
#[path = "multi_tests.rs"]
mod multi_tests;
