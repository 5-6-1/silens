use super::*;
use egui::FontId;

fn inputs<'a>(
    matches: &'a [(usize, usize)], symbols: &'a [String], indent: Option<&'a str>,
) -> ViewInputs<'a> {
    ViewInputs {
        font_size: 14.0,
        font: FontId::monospace(14.0),
        editable: true,
        read_only: false,
        highlight: Some("rs".to_owned()),
        matches,
        current_match: 1,
        block_enter: true,
        indent,
        wrap_on: true,
        symbols,
        keywords: "fn",
        diagnostics: &[],
        inlays: &[],
        lsp_completion: false,
    }
}

#[test]
fn settings_assemble_from_the_tab_view_and_copied_inputs() {
    let matches = [(2usize, 4usize), (8, 12)];
    let symbols = vec!["main".to_owned()];
    let mut view = crate::TabView { edit_offset: 42.0, x_offset: 3.5, ..crate::TabView::default() };
    let settings =
        ViewSettings::assemble(&mut view, None, inputs(&matches, &symbols, Some("    ")));
    assert_eq!(settings.font_size, 14.0);
    assert_eq!(settings.offset, 42.0);
    assert_eq!(settings.x_offset, 3.5);
    assert!(settings.editable);
    assert!(settings.caret);
    assert!(settings.gutter);
    assert_eq!(settings.highlight.as_deref(), Some("rs"));
    assert_eq!(settings.matches, &matches[..]);
    assert_eq!(settings.current_match, 1);
    assert!(settings.block_enter);
    assert_eq!(settings.indent, Some("    "));
    assert!(settings.wrap_enabled);
    assert!(!settings.wrap_measured_elsewhere);
    assert!(settings.complete.is_some());
    assert_eq!(settings.symbols, &symbols[..]);
    assert_eq!(settings.keywords, "fn");
    assert!(settings.diagnostics.is_empty());
    assert!(settings.inlays.is_empty());
}

#[test]
fn read_only_pages_keep_the_caret_but_offer_no_completion() {
    let matches = [];
    let symbols: Vec<String> = Vec::new();
    let mut view = crate::TabView::default();
    let mut input = inputs(&matches, &symbols, None);
    input.editable = false;
    input.read_only = true;
    input.lsp_completion = true;
    input.highlight = None;
    input.wrap_on = false;
    input.indent = None;
    let settings = ViewSettings::assemble(&mut view, None, input);
    assert!(!settings.editable);
    assert!(settings.caret, "a read-only page still shows where the reader is");
    assert!(settings.complete.is_none(), "read-only pages never offer completion");
    assert!(settings.highlight.is_none());
    assert!(!settings.wrap_enabled);
    assert!(settings.indent.is_none());
}

#[test]
fn a_language_service_owned_completion_list_is_not_offered_twice() {
    let matches = [];
    let symbols: Vec<String> = Vec::new();
    let mut view = crate::TabView::default();
    let mut input = inputs(&matches, &symbols, None);
    input.lsp_completion = true;
    let settings = ViewSettings::assemble(&mut view, None, input);
    assert!(settings.editable);
    assert!(settings.caret);
    assert!(
        settings.complete.is_none(),
        "the language service owns completion before its list arrives"
    );
}
