//! What `/`, `?`, `n` and `N` land on, checked against hx 25.07.1.
//!
//! The table in `helix_search.rs` came from a tmux pane: the status column says where the cursor
//! ended, and a `d` afterwards says which bytes the match covered. These tests hold the same
//! cases in code, because a search that starts on the match under the cursor looks plausible and
//! is what hx does not do.

use crate::app::doc::Doc;
use crate::app::helix::Range;
use crate::app::helix_search::{Prompt, smart_case, submit, target};

fn doc(text: &str) -> Doc {
    Doc::new(text.to_owned())
}

#[test]
fn a_search_skips_the_match_under_the_cursor() {
    let doc = doc("one two one\n");
    // `?` aside, the only `two` is ahead of the cursor: 4..7, cursor on its `o` (status 1:7).
    assert_eq!(target(&doc, Range::point(0), "two", true), Some((4, 7, false)));
    // `/one` from the first `one` passes over it and lands on the second without wrapping: the
    // match it left behind is the one under the cursor, not one it ran out of matches for.
    assert_eq!(target(&doc, Range::point(0), "one", true), Some((8, 11, false)));
    // From inside the first word the second `one` is still ahead, so nothing wrapped.
    assert_eq!(target(&doc, Range::point(1), "one", true), Some((8, 11, false)));
}

#[test]
fn a_search_before_the_cursor_wraps_to_the_last_match() {
    let doc = doc("one two one\n");
    assert_eq!(target(&doc, Range::point(0), "one", false), Some((8, 11, true)));
    // From the second `one`, `?` finds the first one.
    assert_eq!(target(&doc, Range::point(8), "one", false), Some((0, 3, false)));
}

#[test]
fn a_repeat_leaves_its_own_match_and_wraps() {
    let doc = doc("a b a b\n");
    // `/a` selects the second `a` (4..5); `n` from there runs off the end and wraps to the first.
    assert_eq!(target(&doc, Range::new(4, 5), "a", true), Some((0, 1, true)));
    // `N` from the same selection walks back to the first `a` without wrapping.
    assert_eq!(target(&doc, Range::new(4, 5), "a", false), Some((0, 1, false)));
}

#[test]
fn smart_case_follows_the_query() {
    let doc = doc("one two one\n");
    assert!(!smart_case("one"), "a lowercase query ignores case");
    assert!(smart_case("ONE"), "one uppercase letter makes it case-sensitive");
    assert_eq!(target(&doc, Range::point(0), "ONE", true), None, "case-sensitive, so no match");
    assert_eq!(target(&doc, Range::point(0), "", true), None, "an empty query searches nothing");
}

#[test]
fn a_submitted_prompt_lands_its_match() {
    let doc = doc("one two one\n");
    let prompt = Prompt { forward: true, text: "two".to_owned() };
    let landed = submit(&doc, Range::point(0), &prompt).expect("`two` matches");
    assert_eq!((landed.range.anchor, landed.range.head), (4, 7));
    assert_eq!(landed.message, None, "a match ahead of the cursor needs no wrap message");

    let prompt = Prompt { forward: true, text: "one".to_owned() };
    let landed = submit(&doc, Range::point(0), &prompt).expect("`one` matches");
    assert_eq!((landed.range.anchor, landed.range.head), (8, 11));
    assert_eq!(landed.message, None, "the second `one` is still ahead of the cursor");

    // Only a search with nothing left ahead wraps, and only that one says so.
    let prompt = Prompt { forward: true, text: "one".to_owned() };
    let landed = submit(&doc, Range::point(9), &prompt).expect("`one` matches");
    assert_eq!((landed.range.anchor, landed.range.head), (0, 3));
    assert_eq!(landed.message.as_deref(), Some("Wrapped around document"));

    let prompt = Prompt { forward: true, text: "missing".to_owned() };
    assert!(submit(&doc, Range::point(0), &prompt).is_none(), "no match, so the range stays");
}

#[test]
fn the_selection_becomes_an_escaped_search_pattern() {
    // hx's `search_selection`: every fragment escaped, identical ones dropped, joined with `|`.
    let doc = doc("a.b a.b x\n");
    let mut helix = crate::app::helix::Helix::default();
    helix.range = Range::new(0, 3);
    helix.others = vec![Range::new(4, 7), Range::new(8, 9)];
    assert_eq!(super::selection_regex(&doc, &helix), "a\\.b|x", "the dot is escaped, `x` follows");
}
