//! `toggle_line_comments`, checked against the rules in `helix-core/src/comment.rs`.
//!
//! The rules worth pinning: every non-blank line has to carry the token before the block counts
//! as commented, the token goes at the first non-whitespace byte of each line, blank lines are
//! skipped, and uncommenting takes a following space only when every line had one.

use super::{first_non_whitespace, toggle_line};
use crate::app::doc::Doc;
use crate::app::helix::Range;

fn toggled(text: &str, ranges: &[(usize, usize)], token: &str) -> (String, Vec<Range>) {
    let mut doc = Doc::new(text.to_owned());
    let ranges: Vec<Range> = ranges.iter().map(|(from, to)| Range::new(*from, *to)).collect();
    let mapped = toggle_line(&mut doc, &ranges, token).expect("something to comment");
    let text = doc.bytes_in(0, doc.len());
    (text, mapped)
}

#[test]
fn a_block_that_is_not_commented_gets_the_token_at_its_first_text_byte() {
    let (text, mapped) = toggled("one\ntwo\n", &[(0, 7)], "#");
    assert_eq!(text, "# one\n# two\n");
    assert_eq!(
        mapped,
        vec![Range::new(2, 11)],
        "the selection grows with the four bytes that went in"
    );
}

#[test]
fn indented_lines_keep_their_indent_in_front_of_the_token() {
    let (text, _) = toggled("  a\n  b\n", &[(0, 6)], "//");
    assert_eq!(text, "  // a\n  // b\n");
}

#[test]
fn no_comment_is_pushed_into_a_blank_line() {
    let (text, _) = toggled("a\n\nb\n", &[(0, 4)], "#");
    assert_eq!(text, "# a\n\n# b\n");
}

#[test]
fn a_fully_commented_block_gets_the_token_back_with_the_space_it_came_with() {
    let (text, mapped) = toggled("# one\n# two\n", &[(0, 11)], "#");
    assert_eq!(text, "one\ntwo\n");
    assert_eq!(mapped, vec![Range::new(0, 7)]);
}

#[test]
fn a_token_without_a_space_keeps_no_space_when_it_comes_back_out() {
    let (text, _) = toggled("#one\n#two\n", &[(0, 8)], "#");
    assert_eq!(text, "one\ntwo\n");
}

#[test]
fn one_uncommented_line_makes_the_whole_block_uncommented() {
    let (text, _) = toggled("# one\ntwo\n", &[(0, 9)], "#");
    assert_eq!(text, "# # one\n# two\n", "hx comments a half-commented block again");
}

#[test]
fn a_line_that_is_only_whitespace_has_no_text_byte() {
    assert_eq!(first_non_whitespace("   \n"), None);
    assert_eq!(first_non_whitespace(" \tx\n"), Some(2));
}

#[test]
fn a_published_token_comments_the_lines_the_selection_covers() {
    let mut session = crate::configure::plain::session::PlainSession::default();
    super::publish(&mut session, Some(std::path::Path::new("a.rs")));
    let mut doc = Doc::new("one\ntwo\n".to_owned());
    let mut helix = crate::app::helix::Helix::default();
    helix.range = Range::new(0, 7);
    assert!(super::keys(&session, &mut doc, &mut helix));
    assert_eq!(doc.bytes_in(0, doc.len()), "// one\n// two\n");
}

#[test]
fn a_file_without_a_known_name_gets_hxs_default_token() {
    let session = crate::configure::plain::session::PlainSession::default();
    // No published token at all: the untitled tab's case. hx comments a buffer with no language
    // with `DEFAULT_COMMENT_TOKEN`, which is `#`, so the line does get commented.
    let mut doc = Doc::new("one\n".to_owned());
    let mut helix = crate::app::helix::Helix::default();
    assert!(super::keys(&session, &mut doc, &mut helix));
    assert_eq!(doc.bytes_in(0, doc.len()), "# one\n");
}
