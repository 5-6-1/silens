//! The pair searches behind `md`, `mr` and `mm`, checked against hx 25.07.1 on the same inputs.
use crate::app::doc::Doc;
use crate::app::helix::Range;
use crate::app::helix_pairs;

fn sample(text: &str) -> Doc {
    Doc::new(text.to_owned())
}

#[test]
fn a_bracket_next_to_the_cursor_is_found() {
    let doc = sample("(abc) def\n");
    // Cursor on the `(`: `mmd` in hx deletes the `)`.
    assert_eq!(helix_pairs::matching(&doc, 0), Some(4));
    // Cursor on the `)` looks the other way.
    assert_eq!(helix_pairs::matching(&doc, 4), Some(0));
    // Cursor inside the pair matches nothing: hx only looks at the character under the cursor.
    assert_eq!(helix_pairs::matching(&doc, 2), None);
    // A plain letter is not a bracket.
    assert_eq!(helix_pairs::matching(&doc, 3), None);
}

#[test]
fn nesting_is_stepped_over() {
    let doc = sample("((a)) b\n");
    assert_eq!(helix_pairs::matching(&doc, 0), Some(4));
    assert_eq!(helix_pairs::matching(&doc, 1), Some(3));
    // The partner of `[` when a `(` closed in between must still be the last `]`.
    let doc = sample("[(a)] b\n");
    assert_eq!(helix_pairs::matching(&doc, 0), Some(4));
}

#[test]
fn the_closest_pair_has_to_enclose_the_range() {
    let doc = sample("(abc) def\n");
    // `md m` on `b` (a point at 2) takes `(` `)`.
    assert_eq!(helix_pairs::closest(&doc, Range::point(2)), Some((0, 4)));
    // A one-line selection inside the pair still fits.
    assert_eq!(helix_pairs::closest(&doc, Range::new(1, 3)), Some((0, 4)));
    // The pair must enclose the whole range: `(abc) def` is not inside `(` `)` from `c` onwards.
    assert_eq!(helix_pairs::closest(&doc, Range::new(2, 8)), None);
    // Outside any pair there is nothing to take.
    assert_eq!(helix_pairs::closest(&doc, Range::point(7)), None);
}

#[test]
fn a_named_quote_pair_pairs_with_itself() {
    let doc = sample("say \"hi\" now\n");
    // `md "` around the `h`.
    assert_eq!(helix_pairs::named(&doc, Range::point(6), '"'), Some((4, 7)));
    // A cursor sitting ON one of the quotes cannot tell which side to search, so hx refuses.
    assert_eq!(helix_pairs::named(&doc, Range::point(4), '"'), None);
}

/// `md m` inside `((a))` takes the inner pair: measured on hx as `(a) b`.
#[test]
fn the_closest_pair_is_the_inner_one() {
    let doc = sample("((a)) b\n");
    assert_eq!(helix_pairs::closest(&doc, Range::point(2)), Some((1, 3)));
}
