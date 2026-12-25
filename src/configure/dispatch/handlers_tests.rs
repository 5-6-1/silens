use super::*;

fn offers(suffix: &str) -> Vec<&'static str> {
    handler_names(Some(suffix))
        .iter()
        .map(|name| CONFIGURES[by_name(name).unwrap()].name())
        .collect()
}

#[test]
fn a_handler_is_only_offered_for_formats_it_can_present() {
    assert_eq!(offers("html"), ["只读", "默认", "十六进制"]);
    assert_eq!(offers("md"), ["Markdown", "只读", "默认", "十六进制"]);
    assert_eq!(offers("jsonc"), ["JSON", "只读", "默认", "十六进制"]);
    assert_eq!(offers("png"), ["图片", "只读", "默认", "十六进制"]);
    assert_eq!(offers("tsv"), ["表格", "只读", "默认", "十六进制"]);
    assert_eq!(offers("svg"), ["SVG", "只读", "默认", "十六进制"]);
}

#[test]
fn the_settings_form_is_never_an_ordinary_file_choice() {
    assert!(!handler_names(Some("html")).iter().any(|name| name == "设置"));
    assert!(handler_names(None).iter().all(|name| name != "设置"));
}
