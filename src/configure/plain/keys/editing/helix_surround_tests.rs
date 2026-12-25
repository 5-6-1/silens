//! The `ms` cases from hx's `surround_add`, and the selection it leaves behind.
//!
//! hx's readings: `ms(` on the `a` of `abc` gives `(a)bc` at `1:3`, and `d` then deletes `(a)`;
//! `v l ms [` gives `[ab]c` and `d` leaves `c`; `ms"` on a single character gives `"a"bc`.
use crate::app::doc::Doc;
use crate::app::helix::Range;
use crate::app::helix_surround::{add, pair};

fn surrounded(text: &str, range: Range, ch: char) -> (String, (usize, usize)) {
    let mut doc = Doc::new(text.to_owned());
    let landed = add(&mut doc, range, ch);
    (doc.slice(0, doc.len()), (landed.anchor, landed.head))
}

/// The brackets pair with their partner and everything else with itself.
#[test]
fn a_bracket_pairs_with_its_partner_and_anything_else_with_itself() {
    assert_eq!(pair('('), ('(', ')'));
    assert_eq!(pair(')'), ('(', ')'));
    assert_eq!(pair('['), ('[', ']'));
    assert_eq!(pair('{'), ('{', '}'));
    assert_eq!(pair('<'), ('<', '>'));
    assert_eq!(pair('"'), ('"', '"'));
    assert_eq!(pair('*'), ('*', '*'));
}

/// One character under the cursor becomes one surrounded character, and the selection covers the
/// whole `(a)` — which is why `d` after `ms` takes three bytes, not one.
#[test]
fn the_cursor_sits_inside_the_pair_that_was_written() {
    assert_eq!(surrounded("abc\n", Range::new(0, 1), '('), ("(a)bc\n".to_owned(), (0, 3)));
    assert_eq!(surrounded("abc\n", Range::new(1, 2), '['), ("a[b]c\n".to_owned(), (1, 4)));
    // A cursor that has not moved yet is an empty range, and it surrounds the character under it.
    assert_eq!(surrounded("abc\n", Range::point(1), '('), ("a(b)c\n".to_owned(), (1, 4)));
}

/// A wider selection is surrounded whole: hx reads `v l ms [` on `abc` as `[ab]c`, and `d` leaves
/// `c`.
#[test]
fn a_whole_selection_goes_inside_one_pair() {
    assert_eq!(surrounded("abc\n", Range::new(0, 2), '['), ("[ab]c\n".to_owned(), (0, 4)));
}

/// The pair goes outside in both directions: a backwards selection keeps pointing backwards, with
/// its head where it was.
#[test]
fn a_backwards_selection_keeps_its_direction() {
    assert_eq!(surrounded("abc\n", Range::new(2, 0), '"'), ("\"ab\"c\n".to_owned(), (4, 0)));
}

/// A pair around an existing one nests instead of replacing: hx reads `(abc)` with the cursor on
/// `a` and `ms[` as `([a]bc)`.
#[test]
fn a_second_pair_nests_inside_the_first() {
    assert_eq!(surrounded("(abc)\n", Range::new(1, 2), '['), ("([a]bc)\n".to_owned(), (1, 4)));
}
