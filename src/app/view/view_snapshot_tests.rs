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

/// A rendered page says what it is instead of handing back the previous text tab's rows.
#[test]
fn a_rendered_page_names_itself_and_keeps_no_rows() {
    let ctx = egui::Context::default();
    ctx.data_mut(|data| {
        data.insert_temp(id(), Snapshot { row_h: 12.0, ..Snapshot::default() });
    });
    note_page(&ctx, "表格");
    let answer = json(&ctx);
    assert!(answer.contains(r#""page":"表格""#), "the page is named: {answer}");
    assert!(!answer.contains(r#""rows":[{""#), "no rows are invented: {answer}");
}

/// Naming the same page twice keeps the frame that was captured under it.
#[test]
fn the_same_page_keeps_its_frame() {
    let ctx = egui::Context::default();
    note_page(&ctx, "文本");
    ctx.data_mut(|data| {
        data.insert_temp(id(), Snapshot { row_h: 12.0, ..Snapshot::default() });
    });
    note_page(&ctx, "文本");
    let answer = json(&ctx);
    assert!(answer.contains(r#""rows":["#), "the frame is still there: {answer}");
}
