use super::*;
use serde_json::json;

fn edit(line: usize, from: usize, to: usize, text: &str) -> Value {
    json!({
        "range": {"start": {"line": line, "character": from}, "end": {"line": line, "character": to}},
        "newText": text
    })
}

#[test]
fn a_partial_selection_claims_only_the_lines_it_touches() {
    let text = "alpha();\r\nbeta();\nlast();";
    assert_eq!(touched_lines(text, (2, 4)), (0, 10));
    assert_eq!(touched_lines(text, (1, 10)), (0, 10));
    assert_eq!(touched_lines(text, (11, 13)), (10, 18));
    assert_eq!(touched_lines(text, (19, 23)), (18, 25));
}

#[test]
fn whole_document_edits_are_cut_to_the_selected_function() {
    let text = "fn add(a:i64){a}\nfn keep(b:i64){b}\n";
    let edits = vec![
        edit(0, 8, 8, " "),
        edit(0, 12, 13, " { "),
        edit(1, 7, 7, " "),
        edit(1, 16, 17, " {\n    b\n}"),
    ];
    let at = text.find("keep").unwrap();
    let kept = restrict_edits(text, &edits, (at + 1, at + 3)).unwrap();
    assert_eq!(kept, vec![edits[2].clone(), edits[3].clone()]);
}

#[test]
fn a_full_selection_keeps_every_edit_and_an_insertion_on_the_next_line_is_excluded() {
    let text = "first\nsecond\n";
    let edits = vec![edit(0, 5, 5, " "), edit(1, 0, 0, "\n"), edit(1, 6, 6, "!")];
    assert_eq!(
        restrict_edits(text, &edits, (0, text.len())).unwrap(),
        vec![edits[0].clone(), edits[1].clone(), edits[2].clone()]
    );
    let first_line = restrict_edits(text, &edits, (1, 4)).unwrap();
    assert_eq!(first_line, vec![edits[0].clone()]);
}

#[test]
fn malformed_server_edits_are_reported_rather_than_silently_skipped() {
    let error = restrict_edits("fn a() {}", &[json!({"newText": "x"})], (0, 3)).unwrap_err();
    assert!(error.contains("range"));
}
