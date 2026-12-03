//! Replace all: one undo step for the whole sweep, and the text it leaves.
//!
//! The freeze the tester reported came from the shape of the edit, not from the search: every
//! replacement opened a transaction of its own, and each transaction keeps the text it replaced,
//! so a page of hits meant a page of full copies.

use crate::app::doc::Doc;

/// The application with one text tab whose model is `text`.
fn app_with(text: &str) -> crate::App {
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState::default());
    app.active = 0;
    app.state[0].edit.editor = Some(Doc::new(text.to_owned()));
    app.find.query = "a".to_owned();
    app.find.replace = "b".to_owned();
    app
}

fn text_of(app: &crate::App) -> String {
    app.state[0].edit.editor.as_ref().map(|doc| doc.text().to_string()).unwrap_or_default()
}

#[test]
fn replace_all_rewrites_every_hit() {
    let mut app = app_with("a x a y a\n");
    app.replace_all();
    assert_eq!(text_of(&app), "b x b y b\n");
}

#[test]
fn one_undo_takes_the_whole_sweep_back() {
    let mut app = app_with("a a a a a\n");
    app.replace_all();
    assert_eq!(text_of(&app), "b b b b b\n");
    let undone = app
        .state
        .get_mut(0)
        .and_then(|state| state.edit.editor.as_mut())
        .map(|doc| doc.undo())
        .unwrap_or(false);
    assert!(undone, "the sweep is one step");
    assert_eq!(text_of(&app), "a a a a a\n");
}

#[test]
fn redo_puts_the_sweep_back_in_one_step() {
    let mut app = app_with("a a a\n");
    app.replace_all();
    let editor = app.state[0].edit.editor.as_mut().expect("a model");
    assert!(editor.undo());
    assert!(editor.redo());
    assert_eq!(text_of(&app), "b b b\n");
}

#[test]
fn many_hits_stay_fast_because_they_share_one_transaction() {
    let mut text = String::new();
    for _ in 0..2_000 {
        text.push_str("a\n");
    }
    let mut app = app_with(&text);
    let started = std::time::Instant::now();
    app.replace_all();
    let took = started.elapsed();
    assert_eq!(text_of(&app).matches('b').count(), 2_000);
    assert!(took.as_secs() < 10, "2000 hits took {took:?}");
}

#[test]
fn twenty_thousand_hits_stay_instant() {
    let mut text = String::new();
    for _ in 0..20_000 {
        text.push_str("the quick brown fox\n");
    }
    let mut app = app_with(&text);
    app.find.query = "fox".to_owned();
    app.find.replace = "cat".to_owned();
    let started = std::time::Instant::now();
    app.replace_all();
    let took = started.elapsed();
    assert_eq!(text_of(&app).matches("cat").count(), 20_000);
    assert!(took.as_secs() < 5, "20 000 hits took {took:?}");
}

/// Closing the card forgets the word, so the next Ctrl+F starts from an empty field.
#[test]
fn closing_the_card_forgets_the_query() {
    let mut app = app_with("a a\n");
    app.find.open = true;
    app.find.query = "配置".to_owned();
    app.find.replace = "x".to_owned();
    app.close_find();
    assert!(app.find.query.is_empty());
    assert!(app.find.replace.is_empty());
    assert!(!app.find.open);
}
