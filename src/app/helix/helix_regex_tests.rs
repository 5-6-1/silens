//! The four transforms on their own, edge cases included: what hx's `selection.rs` does with an
//! anchor, a CRLF ending, or a separator the selection starts with.
use super::super::doc::Doc;
use super::super::helix::Range;
use super::super::helix_regex;

fn doc(text: &str) -> Doc {
    Doc::new(text.to_owned())
}

fn regex(pattern: &str) -> regex::Regex {
    helix_regex::compile(pattern).expect("the test patterns compile")
}

#[test]
fn an_anchor_hit_at_the_end_of_the_selection_is_dropped() {
    // hx drops a match equal to `Range::point(sel.to())`, which is what `$` produces.
    let doc = doc("ab\n");
    let ranges = helix_regex::select_on_matches(&doc, &[Range::new(0, 3)], &regex("$"))
        .expect("the anchor matches");
    assert_eq!(ranges.len(), 1, "the `$` at the end only");
    assert_eq!((ranges[0].from(), ranges[0].to()), (2, 2), "a zero-width range before the newline");
}

#[test]
fn splitting_keeps_the_bytes_between_matches() {
    let doc = doc("a,b,c");
    let pieces = helix_regex::split_on_matches(&doc, &[Range::new(0, 5)], &regex(","));
    let spans: Vec<_> = pieces.iter().map(|r| (r.from(), r.to())).collect();
    assert_eq!(spans, [(0, 1), (2, 3), (4, 5)], "the commas belong to no piece");
}

#[test]
fn a_line_ending_is_one_byte_because_the_model_holds_lf() {
    // The model normalises CRLF on load (see `doc_tests`), so hx's two-byte ending cannot occur;
    // what lands here is the LF the model holds.
    let doc = doc("aa\nbb\n");
    let pieces = helix_regex::split_on_newline(&doc, &[Range::new(0, 6)]);
    let spans: Vec<_> = pieces.iter().map(|r| (r.from(), r.to())).collect();
    assert_eq!(spans, [(0, 2), (3, 5)], "the newline itself belongs to no piece");
}

#[test]
fn a_selection_without_a_trailing_newline_still_closes() {
    let doc = doc("aa\nbb");
    let pieces = helix_regex::split_on_newline(&doc, &[Range::new(0, 5)]);
    let spans: Vec<_> = pieces.iter().map(|r| (r.from(), r.to())).collect();
    assert_eq!(spans, [(0, 2), (3, 5)], "the last line needs no ending to be a piece");
}

#[test]
fn keep_and_remove_are_the_same_filter_one_way_round() {
    let doc = doc("one\ntwo\n");
    let ranges = [Range::new(0, 3), Range::new(4, 7)];
    let kept =
        helix_regex::keep_or_remove(&doc, &ranges, &regex("two"), false).expect("one survives");
    assert_eq!(kept.len(), 1);
    assert_eq!((kept[0].from(), kept[0].to()), (4, 7));
    let dropped =
        helix_regex::keep_or_remove(&doc, &ranges, &regex("two"), true).expect("one survives");
    assert_eq!(dropped.len(), 1);
    assert_eq!((dropped[0].from(), dropped[0].to()), (0, 3));
    assert!(
        helix_regex::keep_or_remove(&doc, &ranges, &regex("z"), false).is_none(),
        "nothing matches, so nothing survives"
    );
}
