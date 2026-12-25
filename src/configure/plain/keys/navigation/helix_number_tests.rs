//! The `Ctrl-a` / `Ctrl-x` rows of the hx measurement table in `docs/helix-parity.md`.
//!
//! Each case is one reading from hx 25.07.1: the text, where the cursor sat, the key, and what the
//! buffer and status column were afterwards. The column is the cursor, so the caret asserted here
//! is the same number hx printed minus one.
use crate::app::doc::Doc;
use crate::app::helix::Range;
use crate::app::helix_number::bump;

fn bump_at(text: &str, at: usize, delta: i64, count: usize) -> (String, Option<usize>) {
    let mut doc = Doc::new(text.to_owned());
    let landed = bump(&mut doc, Range::point(at), delta, count);
    (doc.slice(0, doc.len()), landed.map(|range| range.head))
}

#[test]
fn the_digit_the_cursor_sits_on_moves_by_one() {
    // `v 1234` with the cursor on the `1` reads `v 2234` at `1:3`; on the `2` it reads `v 1334` at
    // `1:4`; on the `3` it reads `v 1244` at `1:5`.
    assert_eq!(bump_at("v 1234\n", 2, 1, 1), ("v 2234\n".to_owned(), Some(2)));
    assert_eq!(bump_at("v 1234\n", 3, 1, 1), ("v 1334\n".to_owned(), Some(3)));
    assert_eq!(bump_at("v 1234\n", 4, 1, 1), ("v 1244\n".to_owned(), Some(4)));
    // `Ctrl-x` on the `1` of `v 41` reads `v 40` at `1:4`.
    assert_eq!(bump_at("v 41\n", 3, -1, 1), ("v 40\n".to_owned(), Some(3)));
}

#[test]
fn a_digit_that_grows_leaves_the_cursor_on_its_last_character() {
    // `9` + 1 gives `10` and hx reports `1:4`: the cursor is on the `0`, not on the `1`.
    assert_eq!(bump_at("v 9\n", 2, 1, 1), ("v 10\n".to_owned(), Some(3)));
    // `0` - 1 gives `-1`, again two characters, again on the last one.
    assert_eq!(bump_at("v 0\n", 2, -1, 1), ("v -1\n".to_owned(), Some(3)));
}

#[test]
fn a_count_multiplies_the_step() {
    // `9` then `Ctrl-a` on the `1` of `v 1` reads `v 10`; `7` then `Ctrl-x` on the `5` reads `v -2`.
    assert_eq!(bump_at("v 1\n", 2, 1, 9), ("v 10\n".to_owned(), Some(3)));
    assert_eq!(bump_at("v 5\n", 2, -1, 7), ("v -2\n".to_owned(), Some(3)));
}

#[test]
fn anything_that_is_not_a_digit_is_left_alone() {
    // hx changed nothing and kept the cursor where it was.
    assert_eq!(bump_at("v a9\n", 2, 1, 1), ("v a9\n".to_owned(), None));
    assert_eq!(bump_at("v -5\n", 2, 1, 1), ("v -5\n".to_owned(), None));
    assert_eq!(bump_at("v 1\n", 4, 1, 1), ("v 1\n".to_owned(), None));
}
