//! The marker in front of a block: where it ends, and what it turns into when it stops being one.

use super::{backspace, degrade, marker, surface};

fn shown_of(prefix: &str, rest: &str) -> String {
    format!("{prefix}{rest}\n")
}

#[test]
fn a_bullet_keeps_its_line_and_loses_its_space() {
    let shown = shown_of("- ", "a");
    assert_eq!(marker(&shown, 2).as_ref().map(|it| &shown[it.clone()]), Some("- "));
    assert_eq!(surface("- ", "a"), "-");
}

#[test]
fn an_ordered_marker_glues_its_dot_to_the_text() {
    let shown = shown_of("1. ", "a");
    assert_eq!(marker(&shown, 3).as_ref().map(|it| &shown[it.clone()]), Some("1. "));
    assert_eq!(surface("1. ", "a"), "1.");
}

#[test]
fn a_quote_needs_the_escape_to_stop_being_one() {
    // `>a` is still a quote, so the marker is written as `\>`, which renders as `>`.
    assert_eq!(surface("> ", "a"), "\\>");
    let shown = shown_of("> ", "a");
    assert_eq!(marker(&shown, 3).as_ref().map(|it| &shown[it.clone()]), Some("> "));
}

#[test]
fn a_task_marker_needs_the_escape_too() {
    let shown = shown_of("- [ ] ", "a");
    assert_eq!(marker(&shown, 6).as_ref().map(|it| &shown[it.clone()]), Some("- [ ] "));
    assert_eq!(surface("- [ ] ", "a"), "\\- [ ]");
}

#[test]
fn a_heading_marker_is_read_at_its_own_width() {
    let shown = "# 标题\n";
    assert_eq!(marker(shown, 2).as_ref().map(|it| &shown[it.clone()]), Some("# "));
    let deeper = "### 标题\n";
    assert_eq!(marker(deeper, 4).as_ref().map(|it| &deeper[it.clone()]), Some("### "));
}

#[test]
fn prose_that_looks_like_a_marker_is_not_one() {
    for line in ["1.5 倍", "--arg", "*强调*", "a > b"] {
        let shown = format!("{line}\n");
        assert_eq!(marker(&shown, 1), None, "{line}");
    }
}

#[test]
fn backspace_at_the_content_start_degrades_a_list_only() {
    let shown = shown_of("- ", "a");
    let (span, text) = degrade(&shown, 2).expect("a downgrade");
    assert_eq!((&shown[span.clone()], text.as_str()), ("- ", "-"));
    assert_eq!(degrade(&shown, 3), None, "inside the text");

    let quoted = shown_of("> ", "a");
    assert_eq!(degrade(&quoted, 2), None, "a quote keeps its bar");

    let heading = "# a\n";
    assert_eq!(degrade(heading, 2), None, "a heading keeps its hashes");
}

#[test]
fn an_empty_item_gives_its_whole_marker_back() {
    // Nothing is written after the marker, so there is no text for it to stay with: the line
    // becomes plain prose instead of keeping a `\- [ ]` nobody asked for.
    let shown = shown_of("- [ ] ", "");
    let (span, text) = degrade(&shown, 6).expect("a downgrade");
    assert_eq!((span.clone(), text.as_str()), (0..6, ""));
    assert_eq!(&shown[..span.start], "");

    let indented = "  - \n";
    let (span, text) = degrade(indented, 4).expect("a downgrade");
    assert_eq!((&indented[span.clone()], text.as_str()), ("- ", ""));
    assert_eq!(span.start, 2, "the indent the reader wrote is kept");
}

#[test]
fn a_backspace_before_a_link_gives_the_bracket_back() {
    let source = "点这里：[例子](https://example.com) 结束。\n";
    let bracket = source.find('[').expect("an opening bracket");
    let open = bracket + 1;
    let (span, text) = backspace(source, open).expect("a bracket escape");
    assert_eq!((span.clone(), text.as_str()), (bracket..bracket, "\\"));
    // The bracket stops being syntax, and the text that follows stays exactly as written.
    assert_eq!(
        format!("{}\\{}", &source[..span.start], &source[span.start..]),
        "点这里：\\[例子](https://example.com) 结束。\n"
    );
}

#[test]
fn a_backspace_before_a_picture_removes_the_whole_picture() {
    let source = "![说明](a.png)\n";
    let picture = 0..source.trim_end().len();
    let (span, text) = backspace(source, 0).expect("a picture goes whole");
    assert_eq!(text, "");
    assert_eq!(
        format!("{}{}", &source[..span.start], &source[span.end..]),
        "",
        "the whole line goes with the picture: {span:?}"
    );
    let _ = picture;
}

#[test]
fn a_backspace_inside_a_word_only_takes_a_character() {
    let source = "abc def\n";
    assert_eq!(backspace(source, 2), None);
}

#[test]
fn a_picture_alone_on_its_line_takes_the_break_with_it() {
    let source = "# 图\n\n![说明](pic.png)\n\n正文\n";
    let at = source.find('!').expect("the picture") + 1;
    let (span, text) = super::backspace(source, at).expect("a picture edit");
    assert_eq!(text, "");
    let left = format!("{}{}", &source[..span.start], &source[span.end..]);
    assert_eq!(left, "# 图\n\n正文\n", "no blank line stays behind");
}

#[test]
fn a_picture_inside_a_sentence_only_goes_itself() {
    let source = "看 ![说明](pic.png) 结束\n";
    let at = source.find('!').expect("the picture") + 1;
    let (span, _) = super::backspace(source, at).expect("a picture edit");
    let left = format!("{}{}", &source[..span.start], &source[span.end..]);
    assert_eq!(left, "看  结束\n");
}

#[test]
fn a_backspace_at_a_cell_start_leaves_the_bar_alone() {
    let source = "| ab | cd |\n| --- | --- |\n| ef | gh |\n";
    let at = source.find("ab").expect("the first cell");
    let (span, text) = super::backspace(source, at).expect("handled, not deleted");
    assert_eq!((span, text.as_str()), (at..at, ""));
}

#[test]
fn a_backspace_inside_a_cell_still_takes_a_character() {
    let source = "| ab | cd |\n";
    let at = source.find("b").expect("inside the cell");
    assert_eq!(super::backspace(source, at), None);
}

#[test]
fn tab_moves_to_the_next_cell_of_the_row() {
    let source = "| ab | cd |\n";
    let at = source.find("ab").expect("the first cell");
    assert_eq!(super::cell_after(source, at), Some(source.find("cd").expect("the second cell")));
}

#[test]
fn tab_on_the_last_cell_moves_to_the_next_row() {
    let source = "| ab | cd |\n| ef | gh |\n";
    let at = source.find("cd").expect("the last cell");
    assert_eq!(super::cell_after(source, at), Some(source.find("ef").expect("the next row")));
}

#[test]
fn shift_tab_goes_back_a_cell() {
    let source = "| ab | cd |\n";
    let at = source.find("cd").expect("the second cell");
    assert_eq!(super::cell_before(source, at), Some(source.find("ab").expect("the first cell")));
}

#[test]
fn tab_skips_the_separator_row() {
    let source = "| ab | cd |\n| --- | --- |\n| ef | gh |\n";
    let at = source.find("cd").expect("the last cell of the header");
    assert_eq!(super::cell_after(source, at), Some(source.find("ef").expect("past the separator")));
}

#[test]
fn tab_outside_a_table_is_not_a_cell_move() {
    let source = "- 一项\n";
    assert_eq!(super::cell_after(source, 3), None);
    assert_eq!(super::cell_before(source, 3), None);
}

#[test]
fn a_selected_row_is_deleted_with_its_break() {
    let source = "| ab | cd |\n| ef | gh |\n";
    let row = source.find("| ef").expect("the second row");
    let row_text = &source[row..];
    let span =
        super::whole_row(source, &(row..row + row_text.trim_end().len())).expect("a row selection");
    assert_eq!(format!("{}{}", &source[..span.start], &source[span.end..]), "| ab | cd |\n");
}

#[test]
fn a_selection_of_one_cell_is_not_a_row() {
    let source = "| ab | cd |\n";
    let cell = source.find("ab").expect("the cell");
    assert!(super::whole_row(source, &(cell..cell + 2)).is_none());
}

#[test]
fn a_backspace_before_a_marker_keeps_the_line_where_it_is() {
    let source = "- 第一项\n- 第二项\n";
    let at = source.find("- 第二项").expect("the second line");
    assert_eq!(backspace(source, at), Some((at..at, String::new())));
}

#[test]
fn a_backspace_at_the_start_of_prose_still_joins() {
    let source = "第一段。\n第二段。\n";
    let at = source.find("第二段").expect("the second line");
    assert_eq!(backspace(source, at), None);
}

#[test]
fn a_backspace_after_a_written_break_takes_the_break_away() {
    let source = "abc\\\ndef\n";
    let at = source.find("def").expect("the second line");
    assert_eq!(backspace(source, at), Some((3..5, String::new())));
}

#[test]
fn a_backspace_after_two_spaces_takes_both_of_them() {
    let source = "abc  \ndef\n";
    let at = source.find("def").expect("the second line");
    assert_eq!(backspace(source, at), Some((3..6, String::new())));
}

#[test]
fn a_backspace_after_a_break_tag_takes_the_tag() {
    let source = "abc<br>\ndef\n";
    let at = source.find("def").expect("the second line");
    assert_eq!(backspace(source, at), Some((3..8, String::new())));
}
