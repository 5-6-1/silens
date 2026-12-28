use super::*;
use serde_json::json;

#[test]
fn signatures_keep_markdown_and_locate_the_active_parameter() {
    let result = json!({
        "signatures": [{
            "label": "fn push(&mut self, value: String)",
            "documentation": {"kind": "markdown", "value": "**Adds** one `value`."},
            "parameters": [
                {"label": [8, 19]},
                {"label": [19, 32], "documentation": {"kind": "markdown", "value": "the `item`"}}
            ]
        }],
        "activeSignature": 4,
        "activeParameter": 1
    });
    let help = signature_help(&result).unwrap();
    assert_eq!(help.active_signature, 0);
    assert_eq!(help.active_parameter, 1);
    assert!(help.signatures[0].documentation.contains("**Adds**"));
    let parameters = &help.signatures[0].parameters;
    assert_eq!(parameters[0].label, "&mut self, ");
    assert_eq!(parameters[1].label, "value: String");
    assert_eq!(parameters[1].range.clone(), Some(19..32));
    assert_eq!(&help.signatures[0].label[19..32], "value: String");
}

#[test]
fn string_labels_and_utf16_ranges_resolve_to_highlightable_slices() {
    let label = "fn go(名字: &str, x: i64)";
    let first = label.find("名字: &str").unwrap();
    let u16_at = |byte: usize| label[..byte].encode_utf16().count();
    let result = json!({
        "signatures": [
            {"label": label, "parameters": [
                {"label": [u16_at(first), u16_at(first + "名字: &str".len())]},
                {"label": "x: i64"}
            ]},
            {"label": "fn a(long_name: &str)", "parameters": [{"label": "long_name: &str"}]},
            {"label": "fn b(other: &str)", "parameters": [{"label": "other: &str"}]}
        ],
        "activeSignature": 0,
        "activeParameter": 1
    });
    let help = signature_help(&result).unwrap();
    assert_eq!(&label[help.signatures[0].parameters[0].range.clone().unwrap()], "名字: &str");
    assert_eq!(&label[help.signatures[0].parameters[1].range.clone().unwrap()], "x: i64");
    // String labels are located in order, so repeated names keep their own parameters.
    let repeated_label = "fn f(value: i64, value: i64)";
    let first = repeated_label.find("value: i64").unwrap();
    let second = repeated_label.rfind("value: i64").unwrap();
    let repeated = json!({"signatures": [{"label": repeated_label, "parameters": [
        {"label": "value: i64"}, {"label": "value: i64"}
    ]}]});
    let repeated = signature_help(&repeated).unwrap();
    assert_eq!(repeated.signatures[0].parameters[0].range.clone(), Some(first..first + 10));
    assert_eq!(repeated.signatures[0].parameters[1].range.clone(), Some(second..second + 10));
}
