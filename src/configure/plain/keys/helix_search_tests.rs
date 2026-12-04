use crate::app::doc::Doc;
use crate::app::helix::Range;
use crate::app::helix_search::{Prompt, submit, target};

fn doc(text: &str) -> Doc {
    Doc::new(text.to_owned())
}

/// `target` as the tests want it: a valid pattern and the match it lands on.
fn lands(doc: &Doc, range: Range, query: &str, forward: bool) -> Option<(usize, usize, bool)> {
    target(doc, range, query, forward).expect("a pattern that compiles")
}

#[test]
fn a_search_skips_the_match_under_the_cursor() {
    let doc = doc("one two one\n");
    // `?` aside, the only `two` is ahead of the cursor: 4..7, cursor on its `o` (status 1:7).
    assert_eq!(lands(&doc, Range::point(0), "two", true), Some((4, 7, false)));
    // `/one` from the first `one` passes over it and lands on the second without wrapping: the
    // match it left behind is the one under the cursor, not one it ran out of matches for.
    assert_eq!(lands(&doc, Range::point(0), "one", true), Some((8, 11, false)));
    // From inside the first word the second `one` is still ahead, so nothing wrapped.
    assert_eq!(lands(&doc, Range::point(1), "one", true), Some((8, 11, false)));
}

#[test]
fn a_search_before_the_cursor_wraps_to_the_last_match() {
    let doc = doc("one two one\n");
    assert_eq!(lands(&doc, Range::point(0), "one", false), Some((8, 11, true)));
    // From the second `one`, `?` finds the first one.
    assert_eq!(lands(&doc, Range::point(8), "one", false), Some((0, 3, false)));
}

#[test]
fn a_repeat_leaves_its_own_match_and_wraps() {
    let doc = doc("a b a b\n");
    // `/a` selects the second `a` (4..5); `n` from there runs off the end and wraps to the first.
    assert_eq!(lands(&doc, Range::new(4, 5), "a", true), Some((0, 1, true)));
    // `N` from the same selection walks back to the first `a` without wrapping.
    assert_eq!(lands(&doc, Range::new(4, 5), "a", false), Some((0, 1, false)));
}

#[test]
fn the_query_is_a_regex_like_hx() {
    let doc = doc("one 42 two\n");
    // `\d+` is a pattern, not a literal: this is what hx's `/` prompt takes.
    assert_eq!(lands(&doc, Range::point(0), "\\d+", true), Some((4, 6, false)));
    // `.` matches any character, so the whole word comes back — and because the cursor sits on
    // its first character the scan starts after it, so this one wraps like hx's does.
    assert_eq!(lands(&doc, Range::point(0), "o.e", true), Some((0, 3, true)));
    // A pattern that can match nothing in the document leaves the range where it is.
    assert_eq!(lands(&doc, Range::point(0), "z{3}", true), None);
    // `$` is a zero-width match at the end of a line, and hx reports it as a real one: the line
    // break sits at byte 10, so the hit is the empty range just before it.
    assert_eq!(lands(&doc, Range::point(0), "$", true), Some((10, 10, false)));
}

#[test]
fn a_pattern_may_match_across_a_line_break() {
    let doc = doc("aa\nbb\n");
    // `\\n` in the prompt is the regex escape for a newline: hx's `/` searches the buffer, not
    // one line of it, so a pattern that spans the break is a match like any other. The cursor's
    // one-character selection ends at byte 1, so the scan starts at 2 and this hit — which starts
    // inside the selection — is only reached by wrapping.
    assert_eq!(lands(&doc, Range::point(0), "a\\nb", true), Some((1, 4, true)));
    // From a cursor with the break behind it, the same pattern is found without wrapping.
    assert_eq!(lands(&doc, Range::new(0, 0), "b\\n", true), Some((4, 6, false)));
}

#[test]
fn a_pattern_that_does_not_compile_is_reported() {
    let doc = doc("one two\n");
    let error = target(&doc, Range::point(0), "(", true).expect_err("`(` does not compile");
    assert!(error.to_lowercase().contains("regex"), "the message names the regex: {error}");
}

#[test]
fn smart_case_follows_the_query() {
    let doc = doc("one two one\n");
    assert_eq!(lands(&doc, Range::point(0), "two", true), Some((4, 7, false)), "lowercase matches");
    assert_eq!(lands(&doc, Range::point(0), "TWO", true), None, "one uppercase letter is enough");
    assert_eq!(lands(&doc, Range::point(0), "Two", true), None, "and any position counts");
    assert_eq!(lands(&doc, Range::point(0), "", true), None, "an empty query searches nothing");
}

#[test]
fn a_submitted_prompt_lands_its_match() {
    let doc = doc("one two one\n");
    let prompt = Prompt { forward: true, text: "two".to_owned() };
    let landed = submit(&doc, Range::point(0), &prompt)
        .expect("a pattern that compiles")
        .expect("`two` matches");
    assert_eq!((landed.range.anchor, landed.range.head), (4, 7));
    assert_eq!(landed.message, None, "a match ahead of the cursor needs no wrap message");

    let prompt = Prompt { forward: true, text: "one".to_owned() };
    let landed = submit(&doc, Range::point(0), &prompt)
        .expect("a pattern that compiles")
        .expect("`one` matches");
    assert_eq!((landed.range.anchor, landed.range.head), (8, 11));
    assert_eq!(landed.message, None, "the second `one` is still ahead of the cursor");

    // Only a search with nothing left ahead wraps, and only that one says so.
    let prompt = Prompt { forward: true, text: "one".to_owned() };
    let landed = submit(&doc, Range::point(9), &prompt)
        .expect("a pattern that compiles")
        .expect("`one` matches");
    assert_eq!((landed.range.anchor, landed.range.head), (0, 3));
    assert_eq!(landed.message.as_deref(), Some("Wrapped around document"));

    let prompt = Prompt { forward: true, text: "missing".to_owned() };
    assert!(
        submit(&doc, Range::point(0), &prompt).expect("a pattern that compiles").is_none(),
        "no match, so the range stays"
    );
}

#[test]
fn the_selection_becomes_an_escaped_search_pattern() {
    // hx's `search_selection`: every fragment escaped, identical ones dropped, joined with `|`.
    let doc = doc("a.b a.b x\n");
    let mut helix = crate::app::helix::Helix::default();
    helix.range = Range::new(0, 3);
    helix.others = vec![Range::new(4, 7), Range::new(8, 9)];
    assert_eq!(
        super::selection_regex(&doc, &helix, false),
        "a\\.b|x",
        "the dot is escaped, `x` follows"
    );
}

#[test]
fn a_whole_word_selection_gets_word_boundaries() {
    // hx's `search_selection_detect_word_boundaries`, the `*` key: `\b` only where the selection
    // starts at a word start and ends at a word end, so a partial word searches itself.
    let doc = doc("A horse is a horse\n");
    let mut helix = crate::app::helix::Helix::default();
    // `e` from the `h` of the first "horse" selects the whole word.
    helix.range = Range::new(2, 7);
    assert_eq!(super::selection_regex(&doc, &helix, true), "\\bhorse\\b");
    // The same range without `*` keeps no boundaries.
    assert_eq!(super::selection_regex(&doc, &helix, false), "horse");
    // A selection starting inside the word searches without a leading boundary.
    helix.range = Range::new(3, 7);
    assert_eq!(super::selection_regex(&doc, &helix, true), "orse\\b");
}
