use super::*;
use crate::lsp::features::expand_completion;

fn open(code: &str, prefix: &str) -> (Doc, SnippetSession) {
    let snippet = expand_completion(code, 2);
    let base = prefix.len();
    let mut doc = Doc::new(format!("{prefix}{}", snippet.text));
    let session =
        SnippetSession::begin(&snippet.stops, base, snippet.text.len(), PathBuf::from("test.rs"))
            .expect("snippet session");
    session.select_current(&mut doc);
    (doc, session)
}

#[test]
fn snippets_remember_primary_fields_and_every_mirror() {
    let snippet = expand_completion("let ${1:name} = $1; // ${2:tag} $1", 2);
    assert_eq!(snippet.text, "let name = name; // tag name");
    let parts: Vec<_> =
        snippet.stops.iter().map(|stop| &snippet.text[stop.start..stop.end]).collect();
    assert_eq!(parts, ["name", "name", "tag", "name"]);
    assert_eq!(snippet.stops.iter().map(|s| s.index).collect::<Vec<_>>(), [1, 1, 2, 1]);
    assert_eq!(
        snippet.stops.iter().map(|s| s.primary).collect::<Vec<_>>(),
        [true, false, true, false]
    );
    assert!(
        SnippetSession::begin(
            &expand_completion("name($0)", 2).stops,
            0,
            8,
            PathBuf::from("test.rs")
        )
        .is_none()
    );
}

#[test]
fn typing_replaces_a_selected_default_and_tab_visits_fields_in_order() {
    let prefix = "fn main() {\n    ";
    let (mut doc, mut session) = open("fn ${1:name}(${2:arg}: i32) {\n\t$0\n}", prefix);
    assert_eq!(doc.selected_text().as_deref(), Some("name"));
    assert!(session.type_text(&mut doc, "t"));
    let first = format!("{prefix}fn t(arg: i32) {{\n\t\n}}");
    assert_eq!(doc.text().as_ref(), first);
    assert_eq!(doc.caret(), prefix.len() + 4);
    assert_eq!(doc.selection(), None);

    assert!(!session.tab(&mut doc, false));
    assert_eq!(doc.selected_text().as_deref(), Some("arg"));
    assert!(session.type_text(&mut doc, "count"));
    let done = format!("{prefix}fn t(count: i32) {{\n\t\n}}");
    assert_eq!(doc.text().as_ref(), done);
    assert!(session.tab(&mut doc, false));
    assert_eq!(doc.caret(), done.find("\n}").unwrap());
    assert_eq!(doc.selection(), None);
}

#[test]
fn shift_tab_keeps_values_and_returns_to_an_earlier_field() {
    let (mut doc, mut session) = open("${1:left} + ${2:right}", "");
    assert!(session.type_text(&mut doc, "a"));
    assert!(!session.tab(&mut doc, false));
    assert_eq!(doc.selected_text().as_deref(), Some("right"));
    assert!(!session.tab(&mut doc, true));
    assert_eq!(doc.selected_text().as_deref(), Some("a"));
    assert!(session.type_text(&mut doc, "b"));
    assert!(!session.tab(&mut doc, false));
    assert_eq!(doc.selected_text().as_deref(), Some("right"));
    assert!(session.type_text(&mut doc, "c"));
    assert_eq!(doc.text().as_ref(), "b + c");
}

#[test]
fn mirrors_follow_the_edit_and_one_undo_restores_every_occurrence() {
    let snippet = expand_completion("let ${1:name} = $1; // $1", 2);
    let mut doc = Doc::new(snippet.text.clone());
    let mut session =
        SnippetSession::begin(&snippet.stops, 0, snippet.text.len(), PathBuf::from("test.rs"))
            .unwrap();
    session.select_current(&mut doc);
    assert!(session.type_text(&mut doc, "bar"));
    assert_eq!(doc.text().as_ref(), "let bar = bar; // bar");
    assert_eq!(doc.caret(), 7);
    assert!(doc.undo());
    assert_eq!(doc.text().as_ref(), "let name = name; // name");
}

#[test]
fn an_owned_undo_group_keeps_separate_keystrokes_in_one_step() {
    let snippet = expand_completion("let ${1:name} = $1; // $1", 2);
    let original = snippet.text.clone();
    let mut doc = Doc::new(original.clone());
    let mut session =
        SnippetSession::begin(&snippet.stops, 0, snippet.text.len(), PathBuf::from("test.rs"))
            .unwrap();
    session.open_undo(&mut doc);
    assert!(session.owns_undo());
    session.select_current(&mut doc);
    assert!(session.type_text(&mut doc, "b"));
    assert!(session.type_text(&mut doc, "ar"));
    assert_eq!(doc.text().as_ref(), "let bar = bar; // bar");
    doc.session(false);
    assert!(doc.undo());
    assert_eq!(doc.text().as_ref(), original);
}

#[test]
fn backspace_walks_code_points_in_every_mirror_and_delete_only_clears_a_selection() {
    let snippet = expand_completion("值：${1:初}（$1）", 2);
    let base = "前缀 ".len();
    let mut doc = Doc::new(format!("前缀 {}", snippet.text));
    let mut session =
        SnippetSession::begin(&snippet.stops, base, snippet.text.len(), PathBuf::from("test.rs"))
            .unwrap();
    session.select_current(&mut doc);
    assert!(session.type_text(&mut doc, "中文"));
    assert_eq!(doc.text().as_ref(), "前缀 值：中文（中文）");
    assert!(session.backspace(&mut doc));
    assert_eq!(doc.text().as_ref(), "前缀 值：中（中）");
    assert_eq!(doc.caret(), base + 9);
    assert!(!session.delete(&mut doc));
    assert_eq!(doc.text().as_ref(), "前缀 值：中（中）");

    let (mut fresh, mut selected) = open("值：${1:初}（$1）", "前缀 ");
    assert!(selected.delete(&mut fresh));
    assert_eq!(fresh.text().as_ref(), "前缀 值：（）");
    assert_eq!(fresh.caret(), base + 6);
}
