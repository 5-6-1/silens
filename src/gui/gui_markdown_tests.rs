//! A Markdown document's two sides: the status pill's word, and the side the body is drawn from.
//!
//! The point of these cases is that the reader's three views of one fact agree — the pill, the
//! tab's own record, and `mode` — because a document whose words say 已编排 while the body shows
//! source is exactly the kind of "display ≠ model" the session keeps paying for.

use crate::*;

/// A real `.md` file opened through the application's own path, so the configuration is resolved
/// from the suffix the way it is for a reader.
fn app_with_markdown(name: &str, text: &str) -> App {
    let dir = std::env::temp_dir().join("just-open-markdown-sides");
    std::fs::create_dir_all(&dir).expect("a place for the fixture");
    let path = dir.join(name);
    std::fs::write(&path, text).expect("the fixture");
    let mut app = crate::App::new();
    app.open(path);
    app
}

#[test]
fn a_markdown_tab_opens_on_its_source_and_says_so() {
    let app = app_with_markdown("sides-a.md", "# Title\n\ntext\n");
    assert!(app.is_markdown());
    // A text file opens to be edited, so the Markdown pair starts on 语法; asking for 已编排 is a
    // deliberate move, exactly like Notepad's `Aa` toggle.
    assert_eq!(app.mode, Mode::Edit);
    assert_eq!(app.markdown_pill(), Some("Aa 语法"));
}

#[test]
fn switching_to_the_rendered_side_moves_the_tab_and_renames_the_pill() {
    let mut app = app_with_markdown("sides-b.md", "# Title\n\ntext\n");
    app.set_markdown_side(true);
    assert!(app.markdown_rendered());
    assert_eq!(app.mode, Mode::View);
    assert_eq!(CONFIGURES[app.resolved_config()].name(), "Markdown");
    assert_eq!(app.markdown_pill(), Some("Aa 已编排格式"));
    // The tab keeps the side, so switching away and back is not a silent revert.
    assert_eq!(app.state[0].file.mode, Mode::View);

    app.set_markdown_side(false);
    assert!(!app.markdown_rendered());
    assert_eq!(app.mode, Mode::Edit, "语法 is the edit side of the same tab");
    assert_eq!(app.markdown_pill(), Some("Aa 语法"));
}

#[test]
fn a_document_that_is_not_markdown_has_no_pill() {
    let mut app = app_with_markdown("sides-c.txt", "plain text\n");
    app.settings.config_for.clear();
    assert!(!app.is_markdown(), "a .txt stays on the plain text configuration");
    assert_eq!(app.markdown_pill(), None);
    // Asking for a side must not invent one: a plain text tab stays where it is.
    let before = app.mode;
    app.set_markdown_side(true);
    assert_eq!(app.mode, before);
}
