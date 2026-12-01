use super::*;

fn at(source: &str, caret: usize) -> (Range<usize>, String) {
    match enter(source, caret, false) {
        Answer::Edit(span, text) => (span, text),
        Answer::Open(span, text, _) => (span, text),
        Answer::Nothing => panic!("Enter was not taken here"),
    }
}

fn typed(source: &str, caret: usize, shift: bool) -> String {
    match enter(source, caret, shift) {
        Answer::Edit(span, text) => {
            let mut out = source.to_owned();
            out.replace_range(span, &text);
            out
        }
        Answer::Open(span, text, _) => {
            let mut out = source.to_owned();
            out.replace_range(span, &text);
            out
        }
        Answer::Nothing => panic!("Enter was not taken here"),
    }
}

/// Where the caret ends up after `enter` at `caret`: the edit's own end, or the place it names.
fn where_it_lands(source: &str, caret: usize) -> usize {
    match enter(source, caret, false) {
        Answer::Edit(span, text) => span.start + text.len(),
        Answer::Open(_, _, place) => place,
        Answer::Nothing => panic!("Enter was not taken here"),
    }
}

#[test]
fn enter_continues_a_bullet() {
    assert_eq!(at("- one", 5), (5..5, "\n- ".to_owned()));
}

#[test]
fn enter_on_an_empty_bullet_ends_the_list() {
    assert_eq!(at("- ", 2), (0..2, "\n".to_owned()));
    assert_eq!(typed("- ", 2, false), "\n");
}

#[test]
fn enter_counts_an_ordered_list_up() {
    assert_eq!(at("3. x", 4).1, "\n4. ".to_owned());
}

#[test]
fn enter_opens_a_fresh_task_box() {
    assert_eq!(at("- [x] done", 10).1, "\n- [ ] ".to_owned());
}

#[test]
fn the_indent_of_the_item_is_kept() {
    assert_eq!(at("  - deep", 8).1, "\n  - ".to_owned());
}

#[test]
fn enter_at_the_end_of_prose_writes_the_break() {
    // A bare newline there would end the paragraph; a written break continues it.
    assert_eq!(at("abc", 3), (3..3, "\\\n".to_owned()));
    assert_eq!(typed("abc", 3, false), "abc\\\n");
}

#[test]
fn enter_in_the_middle_of_prose_splits_the_line() {
    assert_eq!(at("abcd", 2), (2..2, "\n".to_owned()));
    assert_eq!(typed("abcd", 2, false), "ab\ncd");
}

#[test]
fn a_second_enter_makes_the_break_a_paragraph() {
    // The reader pressed Enter at the end of `abc`, then pressed it again on the empty line.
    let once = typed("abc", 3, false);
    assert_eq!(typed(&once, once.len(), false), "abc\n\n");
}

#[test]
fn a_break_already_written_is_not_written_again() {
    assert_eq!(at("abc  ", 5).1, "\n".to_owned());
    assert_eq!(at("abc<br>", 7).1, "\n".to_owned());
}

#[test]
fn a_heading_ends_and_the_next_line_is_prose() {
    assert_eq!(at("# title", 7), (7..7, "\n".to_owned()));
    assert_eq!(typed("# title", 7, false), "# title\n");
}

#[test]
fn enter_above_an_item_opens_an_item() {
    assert_eq!(typed("- x", 0, false), "- \n- x");
}

/// The line Enter opens is the reader's line: they stand after its marker, not on the old one.
#[test]
fn a_line_opened_above_an_item_takes_the_caret() {
    assert_eq!(where_it_lands("- x", 0), 2);
    assert_eq!(where_it_lands("- 第一项\n- 第二项", 12), 14);
}

#[test]
fn a_blank_line_opened_above_prose_takes_the_caret() {
    assert_eq!(where_it_lands("abc", 0), 0);
}

#[test]
fn enter_above_a_paragraph_opens_a_blank_line() {
    assert_eq!(typed("abc", 0, false), "\nabc");
}

#[test]
fn a_line_above_a_chinese_item_opens_an_item_of_its_own() {
    // Two bytes before this line fall inside the `项` of the line above: read as text they panic.
    let source = "- 第一项\n- 第二项";
    assert_eq!(typed(source, 12, false), "- 第一项\n- \n- 第二项");
}

#[test]
fn a_quote_continues_its_bar() {
    assert_eq!(typed("> q", 3, false), "> q\n> ");
}

#[test]
fn shift_enter_stays_inside_the_item() {
    // The break is written and the continuation line is indented under the marker, so the parser
    // keeps it part of the same item.
    assert_eq!(typed("- ab", 4, true), "- ab\\\n  ");
}

#[test]
fn enter_in_a_table_is_not_the_page_s() {
    assert_eq!(enter("| a | b |\n| - | - |", 3, false), Answer::Nothing);
}

#[test]
fn enter_inside_a_fence_writes_a_newline() {
    assert_eq!(typed("```\ncode\n```", 6, false), "```\nco\nde\n```");
}
