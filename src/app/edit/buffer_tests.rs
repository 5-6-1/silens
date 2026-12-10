//! One construction of the buffer and its baseline, for both who ask for them.

use crate::app::doc::Doc;
use crate::app::edit::buffer;

/// A file is read whole, and the baseline is the whole file — not the window the tab opened on.
#[test]
fn a_file_is_read_whole_and_its_baseline_is_the_whole_file() {
    let path = std::env::temp_dir().join("jo-buffer-whole.txt");
    let whole = "first line\nsecond line\nthird line\n";
    std::fs::write(&path, whole.as_bytes()).expect("fixture");
    let (doc, saved) = buffer::build(Some(&path), "first line\n".to_owned(), false);
    assert_eq!(doc.text(), whole, "the buffer is a rope over the whole file");
    assert_eq!(saved, crate::Snapshot::of(whole, false), "the baseline is the same text");
    std::fs::remove_file(&path).ok();
}

/// A document with no file of its own keeps the text that was loaded for it.
#[test]
fn a_document_with_no_file_keeps_what_was_loaded() {
    let (doc, saved) = buffer::build(None, "untitled body".to_owned(), true);
    assert_eq!(doc.text(), "untitled body");
    assert_eq!(saved, crate::Snapshot::of("untitled body", true));
    assert!(saved.crlf, "the CRLF of the loaded form travels with the baseline");
}

/// The provisional baseline of a tab that has no buffer yet is the same snapshot the buffer
/// would produce for the same text: one rule, two moments.
#[test]
fn the_provisional_baseline_is_the_buffers_baseline() {
    let text = "same bytes either way\n";
    let path = std::env::temp_dir().join("jo-buffer-provisional.txt");
    std::fs::write(&path, text.as_bytes()).expect("fixture");
    let (_, saved) = buffer::build(Some(&path), text.to_owned(), false);
    assert_eq!(buffer::window_baseline(text, false), saved);
    std::fs::remove_file(&path).ok();
}

/// Untouched, a tab that just got its buffer is not unsaved.
#[test]
fn a_fresh_buffer_reports_no_modification() {
    let path = std::env::temp_dir().join("jo-buffer-clean.txt");
    std::fs::write(&path, b"body\n").expect("fixture");
    let (doc, saved) = buffer::build(Some(&path), "body\n".to_owned(), false);
    assert!(!saved.differs_from(&doc, false));
    assert_eq!(Doc::new("body\n".to_owned()).text(), doc.text());
    std::fs::remove_file(&path).ok();
}
