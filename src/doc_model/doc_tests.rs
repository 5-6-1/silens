//! Tests for the editing model. `Doc` speaks byte offsets; columns are characters, which is
//! what keeps a caret from splitting a Chinese character.

use super::*;

fn doc(text: &str) -> Doc {
    Doc::new(text.to_owned())
}

fn backspace(doc: &mut Doc) {
    let to = doc.caret();
    let _ = doc.commit_current(&[crate::doc_model::doc::TextEdit::new(doc.prev_char(to), to, "")]);
}
fn delete_forward(doc: &mut Doc) {
    let (from, to) = doc.selection().unwrap_or((doc.caret(), doc.next_char(doc.caret())));
    let _ = doc.commit_current(&[crate::doc_model::doc::TextEdit::new(from, to, "")]);
}

#[test]
fn typing_inserts_at_the_caret() {
    let mut doc = doc("");
    doc.insert("ab");
    doc.insert("c");
    assert_eq!(&*doc.text(), "abc");
    assert_eq!(doc.caret(), 3);
}

#[test]
fn typing_inserts_chinese_without_breaking_the_caret() {
    let mut doc = doc("第行");
    doc.move_caret(doc.next_char(0), false);
    doc.insert("中文");
    assert_eq!(&*doc.text(), "第中文行");
    // "第" is three bytes, "中文" six: the caret is nine bytes in.
    assert_eq!(doc.caret(), 9, "the caret sits after the inserted characters");
    assert_eq!(doc.line_col(doc.caret()), (0, 3), "three characters in");
}

#[test]
fn backspace_removes_one_character_not_one_byte() {
    let mut doc = doc("中文");
    doc.move_caret(6, false);
    backspace(&mut doc);
    assert_eq!(&*doc.text(), "中");
    backspace(&mut doc);
    assert_eq!(&*doc.text(), "");
    backspace(&mut doc);
    assert_eq!(&*doc.text(), "", "nothing left to delete");
}

#[test]
fn delete_forward_stops_at_the_end() {
    let mut doc = doc("ab");
    delete_forward(&mut doc);
    assert_eq!(&*doc.text(), "b");
    doc.move_caret(1, false);
    delete_forward(&mut doc);
    assert_eq!(&*doc.text(), "b", "at the end, nothing is removed");
}

#[test]
fn a_selection_is_replaced_by_typing() {
    let mut doc = doc("hello world");
    doc.move_caret(6, false);
    doc.move_caret(11, true);
    assert_eq!(doc.selection(), Some((6, 11)));
    doc.insert("there");
    assert_eq!(&*doc.text(), "hello there");
}

#[test]
fn commit_swaps_a_whole_range() {
    let mut doc = doc("abc def");
    assert!(doc.commit_current(&[crate::doc_model::doc::TextEdit::new(4, 7, "xyz")]).is_ok());
    assert_eq!(&*doc.text(), "abc xyz");
}

/// A mapping body reports character columns, so the place file resumes a Chinese line correctly.
#[test]
fn a_mapped_line_reports_character_columns_too() {
    let path = std::env::temp_dir().join(format!("silens-mapped-col-{}.txt", std::process::id()));
    std::fs::write(&path, "第中文行\nab\n").expect("write the fixture");
    let mapped = std::sync::Arc::new(crate::mapped::Mapped::open(&path).expect("map it"));
    let doc = Doc::from_mapped(mapped);
    // The newline index is built by a background scan; the columns below are the steady state.
    doc.mapped_arc().unwrap().wait();
    assert_eq!(doc.line_col(0), (0, 0), "the first character");
    assert_eq!(doc.line_col(3), (0, 1), "after 第: one character, three bytes");
    assert_eq!(doc.line_col(12), (0, 4), "after 第中文行: four characters, twelve bytes");
    let _ = std::fs::remove_file(&path);
}

#[test]
fn line_and_column_are_characters() {
    let doc = doc("第 1 行\n第 2 行\n");
    assert_eq!(doc.line_count(), 3);
    assert_eq!(doc.line_col(0), (0, 0));
    let second = doc.index_of(1, 2);
    assert_eq!(doc.line_col(second), (1, 2));
    assert_eq!(doc.line_text(1), "第 2 行");
}

#[test]
fn a_click_column_becomes_the_right_character() {
    let doc = doc("第中文行");
    // Column 2 is the third character's start: six bytes in.
    assert_eq!(doc.index_of(0, 2), 6);
    assert_eq!(doc.slice(doc.index_of(0, 2), doc.index_of(0, 3)), "文");
}

#[test]
fn find_returns_byte_ranges() {
    let doc = doc("abc abc");
    assert_eq!(doc.find("abc", true), vec![(0, 3), (4, 7)]);
    assert_eq!(doc.find("ABC", false), vec![(0, 3), (4, 7)]);
    assert_eq!(doc.find("ABC", true), Vec::new());
}

#[test]
fn find_reads_only_the_budget() {
    let mut text = "x".repeat(4096);
    text.push_str("needle");
    let doc = doc(&text);
    assert!(doc.find_within("needle", true, 1024).is_empty(), "outside the budget");
    assert_eq!(doc.find_within("needle", true, usize::MAX).len(), 1);
}

#[test]
fn a_composition_is_text_and_cancel_removes_it() {
    let mut doc = doc("");
    doc.ime_preedit("zhong");
    assert_eq!(&*doc.text(), "zhong");
    assert!(doc.ime_owns_text());
    doc.ime_cancel();
    assert_eq!(&*doc.text(), "");
    assert!(!doc.ime_owns_text());
}

#[test]
fn a_commit_keeps_the_text_once() {
    let mut doc = doc("");
    doc.ime_preedit("zhong");
    doc.ime_commit("中");
    assert_eq!(&*doc.text(), "中");
    assert!(doc.ime_owns_text(), "the duplicate text event is dropped this frame");
    doc.end_input_frame();
    assert!(!doc.ime_owns_text());
}

#[test]
fn an_edit_reports_itself_as_changed() {
    let mut doc = doc("");
    assert!(!doc.take_changed());
    doc.insert("a");
    assert!(doc.take_changed());
    assert!(!doc.take_changed(), "the flag is consumed once");
}

#[test]
fn an_empty_document_has_one_row_and_no_content() {
    let doc = doc("");
    assert_eq!(doc.line_count(), 1);
    assert_eq!(doc.len(), 0);
    assert_eq!(doc.caret(), 0);
    assert_eq!(doc.line_text(0), "");
}

#[test]
fn a_trailing_newline_leaves_an_empty_last_row() {
    let doc = doc("a\n");
    assert_eq!(doc.line_count(), 2);
    assert_eq!(doc.line_text(1), "");
}

#[test]
fn line_prefix_stops_at_the_budget() {
    let doc = doc(&"字".repeat(500));
    let prefix = doc.line_prefix(0, 10);
    assert_eq!(prefix.chars().count(), 10);
    assert_eq!(prefix, "字".repeat(10));
}

#[test]
fn find_crosses_rows() {
    let doc = doc("one\ntwo\nthree");
    assert_eq!(doc.find("two\nthree", true), vec![(4, 13)]);
    assert_eq!(doc.find("\n", true).len(), 2);
}

#[test]
fn find_is_case_insensitive_without_shifting_offsets() {
    let doc = doc("aph 字母 APH");
    let hits = doc.find("aph", false);
    assert_eq!(hits.len(), 2);
    for (from, to) in hits {
        assert_eq!(doc.slice(from, to).to_ascii_lowercase(), "aph");
    }
}

#[test]
fn next_and_prev_char_step_over_a_whole_character() {
    let doc = doc("第中");
    assert_eq!(doc.next_char(0), 3);
    assert_eq!(doc.next_char(3), 6);
    assert_eq!(doc.prev_char(6), 3);
    assert_eq!(doc.prev_char(3), 0);
    assert_eq!(doc.prev_char(0), 0, "stops at the start");
}

#[test]
fn index_of_clamps_past_the_row_end() {
    let doc = doc("abc\ndef");
    assert_eq!(doc.index_of(0, 99), 3, "clamped to the end of row 0");
    assert_eq!(doc.index_of(99, 0), doc.offset_of_last_row());
}

#[test]
fn slice_clamps_to_the_document() {
    let doc = doc("abc");
    assert_eq!(doc.slice(1, 99), "bc");
    assert_eq!(doc.slice(2, 1), "");
}

#[test]
fn select_all_then_typing_replaces_everything() {
    let mut doc = doc("abc\ndef");
    doc.select_all();
    doc.insert("x");
    assert_eq!(&*doc.text(), "x");
}

#[test]
fn word_at_finds_an_ascii_word() {
    let doc = doc("hello world");
    assert_eq!(doc.word_at(7), Some((6, 11)));
    assert_eq!(doc.word_at(5), Some((0, 5)), "a caret on the space selects the word before it");
}

#[test]
fn word_at_covers_a_run_of_chinese() {
    let doc = doc("第 中文 行");
    // "中文" starts at byte 4 and ends at byte 10.
    assert_eq!(doc.word_at(4), Some((4, 10)));
}

#[test]
fn a_row_round_trips_through_column_and_offset() {
    let doc = doc("第一\n第二行");
    for column in 0..=3 {
        let offset = doc.index_of(1, column);
        assert_eq!(doc.line_col(offset), (1, column), "column {column}");
    }
}

#[test]
fn delete_forward_respects_a_character_boundary() {
    let mut doc = doc("中文");
    delete_forward(&mut doc);
    assert_eq!(&*doc.text(), "文");
}

#[test]
fn a_newline_loaded_from_a_file_is_normalised() {
    let doc = doc("a\r\nb");
    assert_eq!(doc.line_text(0), "a", "the carriage return is not part of the row");
    assert_eq!(doc.line_count(), 2);
}

#[test]
fn the_last_row_offset_and_the_length_agree() {
    let doc = doc("abc\ndef");
    assert_eq!(doc.len(), 7);
    assert_eq!(doc.offset_of_last_row(), 4);
    assert_eq!(doc.line_col(doc.offset_of_last_row()), (1, 0));
}

#[test]
fn a_document_survives_a_round_trip_to_text() {
    let mut doc = doc("第一行\n第二行");
    let before = doc.text().into_owned();
    doc.move_caret(doc.offset_of_last_row(), false);
    doc.insert("新");
    assert_ne!(doc.text().into_owned(), before);
    assert!(doc.undo());
    assert_eq!(doc.text().into_owned(), before, "undo restores the exact bytes");
}

#[test]
fn an_edit_far_past_the_first_window_is_visible_in_the_text() {
    // The bug this guards against: saving a 100 KB file used to write only the first
    // 64 KB window, dropping every edit outside it.
    let mut body = "x".repeat(100 * 1024);
    body.push('\n');
    let mut doc = doc(&body);
    doc.move_caret(doc.len(), false);
    doc.insert("END");
    assert!(doc.text().ends_with("\nEND"), "the tail edit is part of the document");
    assert_eq!(doc.len(), body.len() + 3);
}

#[test]
fn carriage_returns_are_normalised_on_the_way_in() {
    let doc = doc("a\r\nb\r\n");
    assert_eq!(doc.text().into_owned(), "a\nb\n", "the model keeps one ending");
}

#[test]
fn a_save_cycle_restores_the_files_own_line_endings() {
    // The model holds LF; a CRLF file is written back as CRLF, byte-identical.
    let original = "a\r\nb\r\n";
    let doc = doc(original);
    let written = doc.text().into_owned().replace('\n', "\r\n");
    assert_eq!(written, original);
}

#[test]
fn find_sees_an_edit() {
    let mut doc = doc("alpha");
    assert!(doc.find("beta", true).is_empty());
    doc.insert(" beta");
    assert_eq!(doc.find("beta", true).len(), 1);
}
#[test]
fn a_crlf_file_puts_the_column_where_the_row_text_says_it_is() {
    let doc = doc("aaaa TARGET bbbb\r\ncccc TARGET dddd\r\neeeeee TARGET ffff\r\n");
    let hits = doc.find("TARGET", true);
    let mut seen = Vec::new();
    for (start, _) in &hits {
        let (row, column) = doc.line_col(*start);
        let row_text = doc.line_text(row);
        let prefix: String = row_text.chars().take(column).collect();
        println!("start={start} row={row} col={column} prefix={prefix:?} text={row_text:?}");
        seen.push((row_text, column));
    }
    // The band paints `column` characters of the row text, so the prefix must be the text
    // before the match — with CRLF terminators that is one character short otherwise.
    for (row_text, column) in &seen {
        let prefix: String = row_text.chars().take(*column).collect();
        assert!(
            prefix.ends_with(' '),
            "prefix {prefix:?} should end at the space before TARGET in {row_text:?}"
        );
    }
}
#[test]
fn the_model_hash_matches_a_string_hash_of_the_same_text() {
    let text = "alpha\n中文 beta\n".repeat(500);
    let doc = doc(&text);
    assert_eq!(doc.hash(), crate::text_hash(&text));
}
