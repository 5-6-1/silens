//! `_`: trim the whitespace at both ends of every selection — hx's `trim_selections`.
//!
//! Each range keeps its direction (a reversed selection stays reversed) and loses only the blank
//! characters at its ends. A range that is empty, or made of nothing but blanks, is dropped; when
//! nothing survives, the selections collapse onto their cursors, which is what hx does before
//! falling back to `keep_primary_selection`.

use super::doc::Doc;
use super::helix::{Helix, Range};

/// Whether the character before `at` is a blank.
fn blank_before(doc: &Doc, at: usize) -> bool {
    let previous = doc.prev_char(at);
    previous != at && doc.slice(previous, at).chars().all(char::is_whitespace)
}

/// Whether the character at `at` is a blank.
fn blank_at(doc: &Doc, at: usize) -> bool {
    let next = doc.next_char(at);
    next != at && doc.slice(at, next).chars().all(char::is_whitespace)
}

/// Whether two ranges cover any part of the line together, hx's `Selection::overlaps`.
fn overlaps(a: Range, b: Range) -> bool {
    a.from() < b.to() && b.from() < a.to()
}

/// The range without the blanks its ends carry.
fn trimmed(doc: &Doc, range: Range) -> Option<Range> {
    if range.from() == range.to() {
        return None;
    }
    let mut start = range.from();
    let mut end = range.to();
    while start < end && blank_at(doc, start) {
        start = doc.next_char(start);
    }
    while end > start && blank_before(doc, end) {
        end = doc.prev_char(end);
    }
    if start >= end {
        return None;
    }
    // hx keeps `with_direction(range.direction())`: a reversed selection stays reversed.
    let reversed = range.head < range.anchor;
    Some(if reversed { Range::new(end, start) } else { Range::new(start, end) })
}

/// Every selection, trimmed, with the primary where hx puts it: on the trimmed range that still
/// covers the old primary, else on the last one left.
pub(crate) fn trim(doc: &mut Doc, helix: &mut Helix) {
    let old_primary = helix.range;
    let ranges: Vec<Range> =
        std::iter::once(old_primary).chain(helix.others.iter().copied()).collect();
    let mut kept: Vec<Range> = ranges.iter().filter_map(|range| trimmed(doc, *range)).collect();
    if kept.is_empty() {
        helix.range = Range::point(old_primary.cursor(doc));
        helix.others.clear();
        super::helix_apply::sync(doc, helix.range);
        return;
    }
    let at = kept.iter().position(|range| overlaps(*range, old_primary)).unwrap_or(kept.len() - 1);
    helix.range = kept.remove(at);
    helix.others = kept;
    super::helix_apply::sync(doc, helix.range);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn helixed(doc: &mut Doc, range: Range) -> Helix {
        let mut helix = Helix::default();
        helix.range = range;
        super::super::helix_apply::sync(doc, range);
        helix
    }

    #[test]
    fn blanks_at_both_ends_go() {
        let mut doc = Doc::new("  hello  \n".to_owned());
        let mut helix = helixed(&mut doc, Range::new(0, 9));
        trim(&mut doc, &mut helix);
        assert_eq!((helix.range.from(), helix.range.to()), (2, 7));
    }

    #[test]
    fn a_blank_selection_is_dropped() {
        let mut doc = Doc::new("   \n".to_owned());
        let mut helix = helixed(&mut doc, Range::new(0, 3));
        helix.others = vec![Range::new(0, 1)];
        trim(&mut doc, &mut helix);
        assert_eq!(helix.range.from(), helix.range.to(), "the cursor stays, the range closes");
        assert!(helix.others.is_empty(), "a blank selection leaves nothing behind");
    }

    #[test]
    fn a_reversed_selection_stays_reversed() {
        let mut doc = Doc::new("  hi  \n".to_owned());
        let mut helix = helixed(&mut doc, Range::new(6, 0));
        trim(&mut doc, &mut helix);
        assert!(helix.range.head < helix.range.anchor, "the direction survives the trim");
        assert_eq!((helix.range.from(), helix.range.to()), (2, 4));
    }
}
