use super as complete;
use super::{Kind, Popup, prefix_at};
use crate::doc_model::doc::Doc;

/// A document with the caret at `caret`.
fn opened(text: &str, caret: usize) -> Doc {
    let mut doc = Doc::new(text.to_owned());
    doc.move_caret(caret, false);
    doc
}

#[test]
fn the_word_being_typed_is_what_gets_completed() {
    let doc = opened("let counter = 0;\nlet coun", 25);
    let (start, prefix) = prefix_at(&doc, doc.caret()).expect("a word under the caret");
    assert_eq!(prefix, "coun");
    assert_eq!(start, 21);
}

#[test]
fn a_single_character_is_not_worth_a_list() {
    let doc = opened("let c", 5);
    assert!(prefix_at(&doc, doc.caret()).is_none());
}

#[test]
fn the_caret_after_a_space_completes_nothing() {
    let doc = opened("let ab ", 7);
    assert!(prefix_at(&doc, doc.caret()).is_none());
}

#[test]
fn the_vocabulary_is_most_used_first() {
    let doc = opened("alpha beta alpha alpha gamma beta alpha", 0);
    let words = complete::vocabulary_skipping(&doc, 0..0);
    assert_eq!(words[0], ("alpha".to_owned(), 4));
    assert_eq!(words[1], ("beta".to_owned(), 2));
    assert_eq!(words[2], ("gamma".to_owned(), 1));
}

#[test]
fn a_symbol_outranks_a_word_and_a_keyword() {
    let doc = opened("fn x() { co", 11);
    let mut popup = Popup::default();
    complete::offer(&mut popup, &doc, ["counter_of"].into_iter(), "continue const", false);
    assert!(popup.open);
    let texts: Vec<&str> = popup.items.iter().map(|item| item.text.as_str()).collect();
    assert_eq!(texts.first().copied(), Some("counter_of"));
    assert_eq!(popup.items[0].kind, Kind::Symbol);
}

#[test]
fn a_keyword_is_offered_when_nothing_else_matches() {
    let doc = opened("let con", 7);
    let mut popup = Popup::default();
    complete::offer(&mut popup, &doc, [].into_iter(), "continue const", false);
    assert!(popup.open);
    let texts: Vec<&str> = popup.items.iter().map(|item| item.text.as_str()).collect();
    assert!(texts.contains(&"continue"));
    assert!(texts.contains(&"const"));
}

#[test]
fn an_exact_match_is_not_offered_back() {
    let doc = opened("let value", 9);
    let mut popup = Popup::default();
    complete::offer(&mut popup, &doc, [].into_iter(), "value values", false);
    assert!(popup.items.iter().all(|item| item.text != "value"));
    assert!(popup.items.iter().any(|item| item.text == "values"));
}

#[test]
fn the_word_the_caret_is_in_is_never_a_suggestion() {
    // One unique word, the one being typed: nothing else in the file can match, so no list.
    let doc = opened("Gouniquealpha beta", 8);
    let mut popup = Popup::default();
    complete::offer(&mut popup, &doc, [].into_iter(), "", false);
    assert!(!popup.open, "the word being typed came back: {:?}", popup.items.len());

    // The same word typed a second time IS a suggestion, because the copy above is a real one.
    let doc = opened("alpha beta\nal", 13);
    let mut popup = Popup::default();
    complete::offer(&mut popup, &doc, [].into_iter(), "", false);
    assert!(popup.open);
    assert!(popup.items.iter().any(|item| item.text == "alpha"));
}

#[test]
fn nothing_matching_closes_the_list() {
    let doc = opened("let zzz", 7);
    let mut popup = Popup::default();
    complete::offer(&mut popup, &doc, ["alpha"].into_iter(), "beta", false);
    assert!(!popup.open);
}

#[test]
fn accepting_replaces_the_typed_prefix_only() {
    let mut doc = opened("let coun = 0;", 8);
    let mut popup = Popup::default();
    complete::offer(&mut popup, &doc, ["counter"].into_iter(), "", false);
    assert!(popup.open);
    assert!(popup.accept(&mut doc));
    assert_eq!(doc.text(), "let counter = 0;");
    assert_eq!(doc.caret(), 11);
    assert!(!popup.open);
}

#[test]
fn the_highlight_wraps_at_both_ends() {
    let doc = opened("let ab", 6);
    let mut popup = Popup::default();
    complete::offer(&mut popup, &doc, [].into_iter(), "abstract abort abundant", false);
    assert!(popup.items.len() >= 2);
    popup.step(-1);
    assert_eq!(popup.selected, popup.items.len() - 1);
    popup.step(1);
    assert_eq!(popup.selected, 0);
}

#[test]
fn a_list_stops_covering_a_word_the_caret_left() {
    let mut doc = opened("let alpha = alpha;", 6);
    let mut popup = Popup::default();
    complete::offer(&mut popup, &doc, [].into_iter(), "", false);
    assert!(popup.open);
    assert!(popup.still_covers(&doc));
    // The caret steps back onto the space, where there is no word to complete.
    doc.move_caret(3, false);
    assert!(!popup.still_covers(&doc));
    // Back where it was, and the list fits again: moving is not destructive by itself.
    doc.move_caret(6, false);
    assert!(popup.still_covers(&doc));
}

#[test]
fn a_word_with_the_same_letters_still_covers_the_list() {
    let mut doc = opened("let alpha = alpha;", 6);
    let mut popup = Popup::default();
    complete::offer(&mut popup, &doc, [].into_iter(), "", false);
    assert!(popup.open);
    // The second "alpha" begins with what was typed, so the list still describes it: only a
    // caret that left the prefix behind closes the list.
    doc.move_caret(17, false);
    assert!(popup.still_covers(&doc));
}
