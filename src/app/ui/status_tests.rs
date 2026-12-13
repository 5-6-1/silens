//! The status strip's own tests: the line endings it converts, the two slots that must not
//! swallow each other, and the words a page uses to name itself.

use super::*;

#[test]
fn line_endings_convert_both_ways() {
    assert_eq!(convert_line_endings("a\nb\n", true), "a\r\nb\r\n");
    assert_eq!(convert_line_endings("a\r\nb\r\n", false), "a\nb\n");
    // Already CRLF: converting to CRLF must not double the carriage returns.
    assert_eq!(convert_line_endings("a\r\nb\r\n", true), "a\r\nb\r\n");
}

/// A page that is not text says what it is: a bare byte count could be a table or a picture.
#[test]
fn a_page_that_is_not_text_names_itself() {
    let dir = std::env::temp_dir().join("just-open-status-page");
    std::fs::create_dir_all(&dir).expect("temp directory");
    let image = dir.join("pic.png");
    std::fs::write(&image, b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR\0\0\0\0IEND").expect("fixture");
    let mut app = crate::App::new();
    app.open(image.clone());
    assert_eq!(app.page_name(), "图片", "a picture names its page, not just its size");
    let facts = app.facts_text();
    assert!(facts.contains("图片"), "the facts name the page: {facts}");

    let blob = dir.join("blob.bin");
    std::fs::write(&blob, b"\x00\x01\x02\x03\x00\x00\x10\x20\x30\x40\x00\x00").expect("fixture");
    let mut app = crate::App::new();
    app.open(blob);
    assert_eq!(app.page_name(), "二进制", "bytes nothing can draw are just bytes");
    let facts = app.facts_text();
    assert!(facts.contains("二进制"), "the facts name it: {facts}");

    let mut app = crate::App::new();
    app.open(dir.clone());
    let zip = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/container/sample.zip");
    let mut app = crate::App::new();
    app.open(zip);
    // Until archives get a listing of their own (the container stage), a zip is bytes like
    // any other — but it says so, which is what a caller could not learn before.
    let page = app.page_name();
    assert!(page == "二进制" || page == "压缩包", "an archive says what it is: {page}");
    let facts = app.facts_text();
    assert!(facts.contains(&page), "the facts agree with the page name: {facts}");
}

#[test]
fn a_clean_file_does_not_open_with_a_lone_separator() {
    // The bug this pins: every flag in the facts carried its own trailing `·`, so a clean file
    // with no flags rendered `  ·  5 B` — a separator with nothing to its left.
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState {
        edit: crate::TabEdit {
            editor: Some(crate::app::doc::Doc::new("alpha\n".to_owned())),
            ..crate::TabEdit::default()
        },
        ..crate::TabState::default()
    });
    app.active = 0;
    let facts = app.facts_text();
    assert!(!facts.trim_start().starts_with('·'), "no orphan separator: {facts:?}");
    assert!(facts.trim_start().starts_with("6 B"), "the size leads: {facts:?}");
    // Once a flag is there, the dot between it and the size comes back.
    app.state[0].edit.dirty = true;
    let facts = app.facts_text();
    assert!(facts.contains(" · "), "a flag and the size are separated: {facts:?}");
}

#[test]
fn a_message_keeps_its_own_slot_beside_the_position() {
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState {
        edit: crate::TabEdit {
            editor: Some(crate::app::doc::Doc::new("alpha\nbeta\n".to_owned())),
            ..crate::TabEdit::default()
        },
        ..crate::TabState::default()
    });
    app.active = 0;
    let (position, message, facts) = app.status_text();
    assert!(position.starts_with("1:1"), "position first: {position}");
    assert!(message.is_none(), "no message until one is set");
    assert!(facts.contains("B"), "facts still describe the file: {facts}");
    // The line ending is a clickable pill of its own; saying it again here printed `LF` twice.
    assert!(!facts.contains("LF"), "the facts must not repeat the pill: {facts}");
    // A save's note must not evict the line and column it is next to.
    app.notice_info("已保存");
    let (position, message, _) = app.status_text();
    assert_eq!(position, "1:1  ·  3 行");
    assert_eq!(message.as_deref(), Some("已保存"));
}

#[test]
fn a_tab_rule_sizes_that_tab_and_leaves_the_table_alone() {
    // The bug this pins: a rule used to be merged into `config_values`, so `.log` at 16 stole
    // the size of every plain-text file. It now lives on the tab and must stay there.
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::untitled());
    let mut values = crate::configure::ParameterValues::default();
    values.insert("size", 16.0);
    app.state.push(crate::TabState {
        edit: crate::TabEdit {
            editor: Some(crate::app::doc::Doc::new("one line\n".to_owned())),
            ..crate::TabEdit::default()
        },
        file: crate::TabFile { values: Some(values), ..crate::TabFile::default() },
        ..crate::TabState::default()
    });
    app.active = 0;
    let plain = app.resolved_config();
    let table = app.config_values[plain].get("size").copied();
    assert_eq!(app.body_size(), 16.0, "the tab draws at its own size");
    app.set_parameter("size", 18.0);
    assert_eq!(app.body_size(), 18.0, "a change follows the rule onto the tab");
    assert_eq!(
        app.config_values[plain].get("size").copied(),
        table,
        "the shared table never learns about the rule"
    );
}

#[test]
fn the_strip_lets_go_of_a_message_the_log_keeps() {
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState::default());
    app.notice_info("已保存");
    assert_eq!(app.live_notice(), Some("已保存"));
    // Long enough ago that the strip has stopped showing it.
    app.notice_at -= std::time::Duration::from_secs(30);
    assert!(app.live_notice().is_none(), "the strip is not a shelf");
    assert_eq!(app.notices.len(), 1, "the log still has it");
    let (_, message, _) = app.status_text();
    assert!(message.is_none(), "the strip has moved on");
}

/// English is not just the Chinese words swapped out: the unit follows the number, and a number
/// is written as a number (`3`, not `3.0` — Fluent holds it as a float).
#[test]
fn english_counts_its_lines_and_items() {
    use crate::i18n::{Locale, Val, render_in};
    let rows = |n: f64| render_in(Locale::En, "status-rows", &[("total", Val::Num(n))]).unwrap();
    assert_eq!(rows(1.0), "1 line");
    assert_eq!(rows(3.0), "3 lines");
    let zh = |n: f64| render_in(Locale::ZhHans, "status-rows", &[("total", Val::Num(n))]).unwrap();
    assert_eq!(zh(3.0), "3 行");
    let items = render_in(Locale::En, "status-items", &[("count", Val::Num(2.0))]).unwrap();
    assert_eq!(items, "2 items");
}

#[test]
fn a_codec_name_passes_through_but_the_binary_state_is_a_word() {
    // `UTF-8` and `GBK` are names a reader recognises and no translation should touch; "二进制"
    // is a sentence about the file, so it changes with the interface language.
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        assert_eq!(crate::app::ui::status_place::label_of("UTF-8"), "UTF-8");
        assert_eq!(crate::app::ui::status_place::label_of("GBK"), "GBK");
        assert_eq!(crate::app::ui::status_place::label_of("二进制"), "Binary");
    });
    crate::i18n::with_locale(crate::i18n::Locale::ZhHans, || {
        assert_eq!(crate::app::ui::status_place::label_of("二进制"), "二进制");
    });
}

/// A notice is prose, raised in the language the reader had at that moment. A script cannot use
/// a sentence, and it must not get one in Chinese just because the window said so.
#[test]
fn a_notice_never_reaches_the_script_row() {
    for locale in [crate::i18n::Locale::ZhHans, crate::i18n::Locale::En] {
        let mut app = crate::App::new();
        app.tabs.push(crate::Document::untitled());
        app.state.push(crate::TabState {
            edit: crate::TabEdit {
                editor: Some(crate::app::doc::Doc::new("one\n".to_owned())),
                saved: crate::Snapshot::of("one\n", false),
                ..Default::default()
            },
            ..Default::default()
        });
        crate::i18n::with_locale(locale, || app.notice_info("文件打不开：不存在".to_owned()));
        let row = app.status_row();
        assert!(!row.contains("文件"), "prose leaked into the row: {row}");
        assert!(!row.contains("打不开"), "prose leaked into the row: {row}");
        assert!(row.starts_with("status\t"), "{row}");
    }
}

/// Naming an encoding the detector got wrong is a fresh read: the bytes are decoded again with
/// the name given, and the label follows the choice rather than the guess.
#[test]
fn naming_an_encoding_reads_the_file_again() {
    let dir = std::env::temp_dir().join("just-open-status-encoding");
    std::fs::create_dir_all(&dir).expect("temp directory");
    let gbk = dir.join("gbk.txt");
    // 「中文」 in GB18030, then a newline: bytes UTF-8 cannot read.
    std::fs::write(&gbk, [0xD6, 0xD0, 0xCE, 0xC4, b'\n']).expect("fixture");
    let mut app = crate::App::new();
    app.open(gbk);
    assert_eq!(app.active_encoding_label(), Some("GBK"), "the detector names GBK");
    app.set_encoding("UTF-8");
    assert_eq!(app.active_encoding_label(), Some("UTF-8"), "the choice wins over the guess");
    let text = match app.tabs[0].data() {
        crate::Data::Text(text) => text.text.clone(),
        _ => String::new(),
    };
    assert!(text.contains('\u{FFFD}'), "those bytes are not UTF-8: {text:?}");
    app.set_encoding("GBK");
    assert_eq!(app.active_encoding_label(), Some("GBK"), "and back again, from the same bytes");
    let text = match app.tabs[0].data() {
        crate::Data::Text(text) => text.text.clone(),
        _ => String::new(),
    };
    assert_eq!(text, "中文\n", "the file reads as it was written");
}

/// A tab with edits has no bytes on disk that describe the screen, so the name is for the save:
/// re-reading here would throw the edit away.
#[test]
fn an_edited_tab_keeps_the_encoding_for_its_next_save() {
    let dir = std::env::temp_dir().join("just-open-status-encoding-dirty");
    std::fs::create_dir_all(&dir).expect("temp directory");
    let file = dir.join("note.txt");
    std::fs::write(&file, b"first\n").expect("fixture");
    let mut app = crate::App::new();
    app.open(file);
    app.state[0].edit.editor = Some(crate::app::doc::Doc::new("edited text\n".to_owned()));
    app.note_edit_changed(0);
    assert!(app.state[0].edit.dirty, "the fixture must be dirty");
    app.set_encoding("UTF-16 LE");
    assert_eq!(app.active_encoding_label(), Some("UTF-16 LE"), "the name is kept");
    let text = match app.tabs[0].data() {
        crate::Data::Text(text) => text.text.clone(),
        _ => String::new(),
    };
    assert_eq!(text, "first\n", "the buffer was not re-read");
}
