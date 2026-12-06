//! The control channel's destructive commands: what they refuse, and what they no longer do
//! behind the caller's back.
//!
//! A caller on `--cmd` cannot answer the window's cards, so a command that would throw work away
//! has to refuse instead of asking — and it must never answer "done" while doing nothing.

use crate::app::control::op::{Op, Reply};

fn directory(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("jo-op-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a fixture directory");
    dir
}

fn line(reply: &Reply) -> String {
    reply.to_line().trim_end().to_owned()
}

/// `close` on a dirty tab used to drop the tab, and the unsaved text with it, while answering
/// "closed". The caller has no way to answer a card, so it must be told no.
#[test]
fn closing_a_dirty_tab_is_refused_and_the_tab_stays() {
    let dir = directory("close-dirty");
    let file = dir.join("notes.txt");
    std::fs::write(&file, "one\n").expect("the fixture");
    let mut app = crate::App::new();
    app.open(file.clone());
    app.ensure_buffer();
    app.state[0].edit.editor.as_mut().expect("an editor").insert("two");
    app.state[0].edit.dirty = true;

    let answer = app.run(Op::Close);

    assert!(line(&answer).starts_with("error: "), "a refusal says so: {}", line(&answer));
    assert_eq!(app.tabs.len(), 1, "the tab is still open");
    std::fs::remove_dir_all(dir).expect("clean up");
}

/// A clean tab still closes: the refusal is about unsaved work, not about `close` itself.
#[test]
fn closing_a_clean_tab_still_works() {
    let dir = directory("close-clean");
    let file = dir.join("notes.txt");
    std::fs::write(&file, "one\n").expect("the fixture");
    let mut app = crate::App::new();
    app.open(file);

    let answer = app.run(Op::Close);

    assert_eq!(line(&answer), "closed");
    assert!(app.tabs.is_empty(), "the clean tab is gone");
    std::fs::remove_dir_all(dir).expect("clean up");
}

/// `open` on a path that is not there answered `ok` with a tab count and left an empty tab
/// behind: a typo looked like a file, and the count lied about what was open.
#[test]
fn opening_a_missing_path_is_refused_and_opens_nothing() {
    let dir = directory("open-missing");
    let mut app = crate::App::new();

    let answer = app.run(Op::Open(dir.join("nope.txt")));

    assert!(line(&answer).starts_with("error: "), "a refusal says so: {}", line(&answer));
    assert!(line(&answer).contains("nope.txt"), "it names the path: {}", line(&answer));
    assert!(app.tabs.is_empty(), "no tab was created");
    std::fs::remove_dir_all(dir).expect("clean up");
}

/// `syntax` with no argument asked nothing and deleted the setting instead. It now reports, and
/// clearing is spelled `syntax clear`.
#[test]
fn syntax_without_an_argument_only_reports() {
    let dir = directory("syntax-query");
    let file = dir.join("script.rs");
    std::fs::write(&file, "fn main() {}\n").expect("the fixture");
    let mut app = crate::App::new();
    app.open(file);
    app.settings.syntax.insert("rs".to_owned(), "rust".to_owned());

    let answer = app.run(Op::Syntax(String::new()));

    assert_eq!(line(&answer), "rs -> rust", "a bare `syntax` reads the setting back");
    assert_eq!(app.settings.syntax.get("rs").map(String::as_str), Some("rust"), "and keeps it");

    let answer = app.run(Op::Syntax("clear".to_owned()));

    assert_eq!(line(&answer), "rs -> 自动", "clearing says what it did");
    assert!(!app.settings.syntax.contains_key("rs"), "and now it is gone");
    std::fs::remove_dir_all(dir).expect("clean up");
}

/// `compare on` used to answer "on" whatever was on screen, so a switch that had nothing to
/// put in the column looked like it had failed. The answer now names what this page shows.
#[test]
fn compare_says_what_this_page_puts_in_the_column() {
    let dir = directory("compare-says");
    let page = dir.join("notes.md");
    std::fs::write(&page, "# 一\n\n正文\n").expect("the fixture");
    let mut app = crate::App::new();
    app.open(page);

    let answer = line(&app.run(Op::Compare(true)));

    assert!(answer.starts_with("compare on"), "the switch says its state: {answer}");
    assert!(answer.contains("源码"), "a rendered page mirrors its bytes: {answer}");

    let plain = dir.join("notes.txt");
    std::fs::write(&plain, "one\n").expect("the fixture");
    app.open(plain);
    app.state[app.active].file.view_config = None;
    app.state[app.active].file.edit_config = None;

    let answer = line(&app.run(Op::Compare(true)));

    assert!(answer.contains("没有伴随列"), "plain text has nothing to mirror: {answer}");
    std::fs::remove_dir_all(dir).expect("clean up");
}
