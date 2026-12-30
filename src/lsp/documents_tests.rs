use super::*;

#[test]
fn utf16_columns_map_through_cjk_emoji_and_crlf() {
    let text = "a中😀z\r\nnext";
    assert_eq!(offset_at(text, 0, 1), 1);
    assert_eq!(offset_at(text, 0, 2), 4);
    assert_eq!(offset_at(text, 0, 4), 8);
    assert_eq!(position_of(text, 8), (0, 4));
    assert_eq!(offset_at(text, 1, 2), 13);
    assert_eq!(offset_at(text, 1, 99), text.len());
    assert_eq!(position_of(text, text.len()), (1, 4));
    assert_eq!(offset_at(text, 99, 99), text.len());
}

#[test]
fn an_inlay_request_ends_on_a_line_that_exists() {
    // A file without a final newline still has a line index at its last character, not one past it.
    let text = "first\r\nsecond\r\n\r\nfn last() {}";
    assert_eq!(end_position(text), (3, 12));
    let shorter = text.lines().count();
    assert!(end_position(text).0 < shorter, "the old line-count end was out of bounds");
    assert_eq!(end_position("first\r\n"), (0, 5));
    assert_eq!(end_position("first\n"), (0, 5));
    assert_eq!(end_position(""), (0, 0));
    assert_eq!(end_position("only"), (0, 4));
    // UTF-16 columns: the final line has two CJK characters followed by a wide emoji.
    assert_eq!(end_position("a\r\n中文😀"), (1, 4));
}

#[test]
fn markup_becomes_text_and_bad_positions_clamp() {
    assert_eq!(
        plain_markup("# Title\nUse **`x`** [docs](http://a)\n```rs\nfn x() {}\n```"),
        "Title\nUse x docs\nfn x() {}"
    );
    let hover = serde_json::json!({"contents":{"kind":"markdown","value":"**fn** main"}});
    assert_eq!(hover_text(&hover), "fn main");
    assert_eq!(offset_at("abc", 0, 3), 3);
}

#[test]
fn a_completion_text_edit_keeps_its_own_replacement_range() {
    let response = serde_json::json!([{
        "label": "greeting",
        "detail": "fn() -> String",
        "textEdit": {
            "range": {"start": {"line": 2, "character": 4}, "end": {"line": 2, "character": 6}},
            "newText": "greeting"
        }
    }]);
    let list = completions(&response);
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].insert, "greeting");
    assert_eq!(list[0].replace, Some(((2, 4), (2, 6))));
    let snippet = serde_json::json!([{
        "label": "println!",
        "insertTextFormat": 2,
        "textEdit": {
            "range": {"start": {"line": 0, "character": 0}, "end": {"line": 0, "character": 1}},
            "newText": "println!($1)"
        }
    }]);
    let list = completions(&snippet);
    assert_eq!(list[0].insert, "println!($1)");
    assert_eq!(
        list[0].replace,
        Some(((0, 0), (0, 1))),
        "an explicit text edit keeps the range the server asked for"
    );
    let detailed = serde_json::json!([{
        "label": "push",
        "labelDetails": {"detail": "(item: T)", "description": "Vec<T>"},
        "detail": "fn push"
    }]);
    let list = completions(&detailed);
    assert_eq!(list[0].label, "push");
    assert_eq!(list[0].label_detail, "(item: T)");
    assert_eq!(list[0].label_description, "Vec<T>");
}

#[test]
fn a_completion_range_covers_the_whole_identifier_it_lands_in() {
    let text = "let count = greeter.greeting();";
    let start = text.find("greeting").unwrap();
    let after_g = start + 1;
    assert_eq!(completion_range(text, start, after_g), (start, start + "greeting".len()));
    // A caret in the middle of the word leaves both the old prefix and suffix to remove.
    let mid = start + 4;
    assert_eq!(completion_range(text, mid, mid), (start, start + "greeting".len()));
    let quoted = "include!(\"src/ma\")";
    let from = quoted.find("src").unwrap();
    let to = quoted.find("ma\"").unwrap() + 2;
    assert_eq!(completion_range(quoted, from, to), (from, to));
}

#[test]
fn completion_uses_the_replace_range_of_an_insert_replace_edit() {
    let response = serde_json::json!([{
        "label": "greeting",
        "textEdit": {
            "insert": {"start": {"line": 0, "character": 4}, "end": {"line": 0, "character": 4}},
            "replace": {"start": {"line": 0, "character": 4}, "end": {"line": 0, "character": 12}},
            "newText": "greeting"
        }
    }]);
    let list = completions(&response);
    assert_eq!(list[0].replace, Some(((0, 4), (0, 12))));
}

#[test]
fn incremental_changes_are_local_and_measured_in_the_old_text() {
    assert_eq!(incremental_change("same\r\ntext", "same\r\ntext"), None);
    assert_eq!(
        incremental_change("fn main() {\n}\n", "fn main() {\n    let x = 1;\n}\n"),
        Some(Change { start: (1, 0), end: (1, 0), text: "    let x = 1;\n".to_owned() })
    );
    assert_eq!(
        incremental_change("abc", "ac"),
        Some(Change { start: (0, 1), end: (0, 2), text: String::new() })
    );
    assert_eq!(
        incremental_change("old", "brand new"),
        Some(Change { start: (0, 0), end: (0, 3), text: "brand new".to_owned() })
    );
}

#[test]
fn incremental_changes_preserve_utf16_and_multiline_positions() {
    assert_eq!(
        incremental_change("第一行\nabc\n", "第一行\n新增\nabc\n"),
        Some(Change { start: (1, 0), end: (1, 0), text: "新增\n".to_owned() })
    );
    assert_eq!(
        incremental_change("a\r\nold\r\nz", "a\r\nnew\r\nz"),
        Some(Change { start: (1, 0), end: (1, 3), text: "new".to_owned() })
    );
    // A change inside the astral character's line still uses UTF-16 columns, not bytes.
    let old = "let greeting = \"中文😀\";";
    let new = "let greeting = \"中文😎\";";
    let change = incremental_change(old, new).unwrap();
    assert_eq!(change.start, (0, 18));
    assert_eq!(change.end, (0, 20));
    assert_eq!(change.text, "😎");
}
