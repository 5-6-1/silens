use super::*;

#[test]
fn a_forward_range_puts_its_cursor_before_the_head() {
    // hx: `cursor()` of a forward range is `prev_grapheme(head)`; the cursor cell is the one the
    // selection stops before.
    let doc = Doc::new("one two\n".to_owned());
    assert_eq!(cursor_of(&doc, 0, 4), doc.prev_char(4));
    assert_eq!(cursor_of(&doc, 4, 0), 0);
}

#[test]
fn a_range_covers_the_rows_it_spans() {
    let doc = Doc::new("one\ntwo\nthree\n".to_owned());
    // Bytes: `one\n` = 0..4, `two\n` = 4..8, `three\n` = 8..14.
    assert_eq!(reach(&doc, 0, 1, 9, 3), Some((1, 3)));
    assert_eq!(reach(&doc, 1, 1, 9, 3), Some((0, 3)));
    assert_eq!(reach(&doc, 2, 1, 9, 5), Some((0, 1)));
    assert_eq!(reach(&doc, 3, 1, 9, 5), None);
}

#[test]
fn text_is_json_escaped() {
    assert_eq!(serde_text("a\tb\"c\\d"), r#""a\tb\"c\\d""#);
}
