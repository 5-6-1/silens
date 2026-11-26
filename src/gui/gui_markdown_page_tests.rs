//! The rendered page and the buffer: one document, so what the buffer says is what is drawn.

use super::gui_markdown_tests::{app_with_markdown, window_texts};

/// The page draws the buffer, not the bytes on disk: the file still says `old`, the buffer now says
/// `live`, and the page must show what the reader is looking at.
#[test]
fn the_page_draws_the_buffer_and_not_the_file() {
    let mut app = app_with_markdown("sides-live.md", "old\n");
    let ctx = egui::Context::default();
    app.run(crate::app::control::op::Op::Config("Markdown".to_owned()));
    // The app notices the fixture is newer than the session and reloads it; let that settle first,
    // or the reload would replace the buffer this case is about.
    window_texts(&ctx, &mut app);
    window_texts(&ctx, &mut app);
    // The buffer's own text, written the way an edit would leave it; the `Document` still holds
    // what the fixture wrote to disk.
    app.state[0].edit.editor = Some(crate::app::doc::Doc::new("live\n".to_owned()));
    let texts = window_texts(&ctx, &mut app);
    assert!(texts.iter().any(|text| text == "live"), "the page shows the buffer: {texts:?}");
    assert!(!texts.iter().any(|text| text == "old"), "not the file on disk: {texts:?}");
}

/// A Markdown file opens as the page, not as the source it was typed in: the same buffer, drawn.
#[test]
fn a_markdown_file_opens_as_the_page() {
    let mut app = app_with_markdown("opens-as-page.md", "# 标题\n\nplain words\n");
    let ctx = egui::Context::default();
    app.run(crate::app::control::op::Op::Config("Markdown".to_owned()));
    let texts = window_texts(&ctx, &mut app);
    assert_ne!(app.mode, crate::Mode::Edit, "the page, not the source: {texts:?}");
    assert!(texts.iter().any(|text| text == "标题"), "the heading is drawn: {texts:?}");
    assert!(!texts.iter().any(|text| text.contains('#')), "no source markers: {texts:?}");
}

/// Editing one block replaces that block's bytes and nothing around them.
#[test]
fn a_block_edit_replaces_only_that_block() {
    let mut app = app_with_markdown("block-edit.md", "alpha beta\n\ngamma\n");
    let span = 6..10;
    app.edit_span(span.clone(), "BETA");
    assert_eq!(super::gui_markdown_tests::whole(&app), "alpha BETA\n\ngamma\n");
    assert!(app.state[0].edit.dirty, "an edit makes the tab dirty");
}

/// A block session is one undo step, so `Ctrl+Z` takes back the block and not half of it.
#[test]
fn a_block_edit_undoes_in_one_step() {
    let mut app = app_with_markdown("block-undo.md", "alpha beta\n\ngamma\n");
    app.edit_span(6..10, "BETA");
    let doc = app.state[0].edit.editor.as_mut().expect("a buffer");
    doc.undo();
    assert_eq!(super::gui_markdown_tests::whole(&app), "alpha beta\n\ngamma\n");
}

/// Clicking in and out of a block without typing must not dirty the tab or spend an undo step.
#[test]
fn an_unchanged_block_costs_nothing() {
    let mut app = app_with_markdown("block-same.md", "alpha beta\n");
    app.edit_span(0..10, "alpha beta");
    assert!(!app.state[0].edit.dirty, "no change, no modification");
}

/// A range the document does not have is refused instead of clamped: a page must not guess.
#[test]
fn a_span_past_the_end_is_refused() {
    let mut app = app_with_markdown("block-past.md", "alpha\n");
    app.edit_span(0..99, "nope");
    assert_eq!(super::gui_markdown_tests::whole(&app), "alpha\n");
}
