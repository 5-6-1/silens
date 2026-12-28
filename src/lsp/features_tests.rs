use super::*;
use serde_json::json;

#[test]
fn inlay_labels_join_parts_and_map_utf16_positions() {
    let text = "let x = 中;";
    let result = json!([
        {"position": {"line": 0, "character": 4}, "label": ": ", "paddingLeft": true, "kind": 1},
        {"position": {"line": 0, "character": 9}, "label": [{"value": ": "}, {"value": "i32"}], "tooltip": {"kind": "markdown", "value": "**type**"}}
    ]);
    let hints = inlay_hints(&result, text);
    assert_eq!(hints.len(), 2);
    assert_eq!(hints[0].byte, 4);
    assert!(hints[0].padding_left);
    assert_eq!(hints[1].byte, 11);
    assert_eq!(hints[1].text, ": i32");
    assert_eq!(hints[1].tooltip.as_deref(), Some("**type**"));
}

#[test]
fn snippets_expand_defaults_choices_escapes_and_first_tab_stop() {
    let snippet = expand_snippet(r#"println!(${1:"hi {\$name}"}, ${2:0})$0"#);
    assert_eq!(snippet.text, r#"println!("hi {$name}", 0)"#);
    let (start, end) = snippet.selection.unwrap();
    assert_eq!(&snippet.text[start..end], r#""hi {$name}""#);
    let choice = expand_snippet("${1|red,green,blue|} $1");
    assert_eq!(choice.text, "red red");
    assert_eq!(choice.selection, Some((0, 3)));
    let final_only = expand_snippet("name($0)");
    assert_eq!(final_only.selection, Some((5, 5)));
    assert_eq!(expand_completion("plain", 1).text, "plain");
    assert_eq!(expand_completion("f($1)", 2).text, "f()");
}
