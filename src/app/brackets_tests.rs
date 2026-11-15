//! Depth and marks of the bracket scanner, and the colours that follow from them.

use super::{Depths, Lexer, Mark};

fn marks(text: &str) -> (Vec<Mark>, i32) {
    Lexer::default().marks(text, 0)
}

#[test]
fn a_bracket_carries_the_depth_it_sits_at() {
    let (marks, end) = marks("f(a[b])");
    assert_eq!(end, 0);
    let depths: Vec<(usize, i32)> = marks.iter().map(|mark| (mark.at, mark.depth)).collect();
    // `(` opens at 0, `[` at 1, `]` closes to 1, `)` closes to 0.
    assert_eq!(depths, vec![(1, 0), (3, 1), (5, 1), (6, 0)]);
}

#[test]
fn a_bracket_in_a_string_or_a_comment_is_not_marked() {
    let (marks, end) = marks("let s = \")\"; // )(\nlet t = 1;");
    assert!(marks.is_empty(), "nothing outside code counts: {marks:?}");
    assert_eq!(end, 0);
}

#[test]
fn a_depth_carries_between_rows() {
    let mut lexer = Lexer::default();
    let (first, depth) = lexer.marks("fn a() {", 0);
    assert_eq!(first.len(), 3, "fn a() is two, the block one");
    assert_eq!(depth, 1);
    let (second, depth) = lexer.marks("    { let x = 1; }", depth);
    assert_eq!(second.len(), 2);
    assert_eq!(depth, 1, "the inner block opened and closed");
    let (_, depth) = lexer.marks("}", depth);
    assert_eq!(depth, 0);
}

#[test]
fn the_depth_index_walks_one_row_at_a_time() {
    let text = "fn a() {\n    b();\n}\n";
    let doc = crate::app::doc::Doc::new(text.to_owned());
    let mut depths = Depths::new(4);
    assert_eq!(depths.entry_of(0).map(|e| e.depth), Some(0));
    assert_eq!(depths.entry_of(2), None);
    depths.grow(&doc, doc.line_count(), std::time::Duration::from_secs(1));
    assert_eq!(depths.entry_of(3).map(|e| e.depth), Some(0), "the last row is known");
    assert_eq!(depths.entry_of(1).map(|e| e.depth), Some(1), "inside the body");
    assert_eq!(depths.entry_of(2).map(|e| e.depth), Some(1), "the closing row starts inside");
}
