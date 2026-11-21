use super::*;

fn doc(text: &str) -> Doc {
    Doc::new(text.to_owned())
}

#[test]
fn a_div_folds_to_its_closing_tag() {
    let text = "<div>\n  <p>one</p>\n  <p>two</p>\n</div>\n<p>after</p>\n";
    assert_eq!(tag_end(&doc(text), 0), Some(4));
    assert_eq!(tag_end(&doc(text), 1), None, "a one-line element hides nothing");
    assert_eq!(tag_end(&doc(text), 4), None, "a closing tag opens nothing");
}

#[test]
fn a_closing_tag_and_a_comment_are_not_openings() {
    let text = "</div>\n<!-- <div> -->\n<!doctype html>\n<?xml version=\"1.0\"?>\n";
    let scan = |row: usize| tag_end(&doc(text), row);
    assert_eq!(scan(0), None);
    assert_eq!(scan(1), None, "a tag inside a comment opens nothing");
    assert_eq!(scan(2), None);
    assert_eq!(scan(3), None);
}

#[test]
fn void_elements_and_self_closing_tags_never_open() {
    let text = "<img src=\"a.png\">\n<br>\n<div class=\"a\"/>\n";
    let scan = |row: usize| tag_end(&doc(text), row);
    assert_eq!(scan(0), None);
    assert_eq!(scan(1), None);
    assert_eq!(scan(2), None, "a tag that closes itself hides nothing");
}

#[test]
fn nesting_counts_only_the_tag_that_was_opened() {
    let text = "<section>\n  <div>\n    <div>inner</div>\n  </div>\n</section>\n";
    let scan = |row: usize| tag_end(&doc(text), row);
    assert_eq!(scan(0), Some(5), "the section closes last");
    assert_eq!(scan(1), Some(4), "the outer div closes first");
}

#[test]
fn a_tag_inside_a_string_on_the_same_line_still_counts_by_name() {
    // The same lie the brace scanner tells: this is a name counter, not a parser, and the
    // answer is a fold the reader can undo rather than a document that changed.
    let text = "<div>\n  <span title=\"</div>\">x</span>\n</div>\n";
    assert_eq!(tag_end(&doc(text), 0), Some(3));
}

#[test]
fn a_name_that_never_closes_offers_nothing() {
    let text = "<div>\n  <p>open forever\n";
    assert_eq!(tag_end(&doc(text), 0), None);
}
