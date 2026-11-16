//! The pairing rules, exercised without a window.

use super::super::doc::Doc;
use super::{Plan, deletes_pair, plan};

fn doc(text: &str, caret: usize) -> Doc {
    let mut doc = Doc::new(text.to_owned());
    doc.move_caret(caret, false);
    doc
}

#[test]
fn an_opening_bracket_brings_its_partner() {
    assert_eq!(plan(&doc("", 0), "("), Plan::Pair("()"));
    assert_eq!(plan(&doc("", 0), "["), Plan::Pair("[]"));
    assert_eq!(plan(&doc("", 0), "{"), Plan::Pair("{}"));
    assert_eq!(plan(&doc("let x = ", 8), "("), Plan::Pair("()"));
}

#[test]
fn a_bracket_before_a_word_is_left_alone() {
    // Wrapping a call while typing `(` would otherwise add a `)` the reader did not ask for.
    assert_eq!(plan(&doc("foo", 0), "("), Plan::Leave);
    // `((` must not become `(()`.
    assert_eq!(plan(&doc("(", 1), "("), Plan::Leave);
}

#[test]
fn quotes_pair_around_a_word_but_not_inside_one() {
    assert_eq!(plan(&doc("", 0), "\""), Plan::Pair("\"\""));
    assert_eq!(plan(&doc("say ", 4), "'"), Plan::Pair("''"));
    // `don't`: the quote follows a letter, so it is a character, not an opening.
    assert_eq!(plan(&doc("don", 3), "'"), Plan::Leave);
}

#[test]
fn typing_a_closing_bracket_that_is_already_there_steps_over_it() {
    // Caret between the two halves of "()".
    assert_eq!(plan(&doc("()", 1), ")"), Plan::Skip);
    // Caret at the end of "()" — there is nothing to step over.
    assert_eq!(plan(&doc("()", 2), ")"), Plan::Leave);
    assert_eq!(plan(&doc("a\"\"", 2), "\""), Plan::Skip);
}

#[test]
fn a_selection_is_replaced_rather_than_wrapped() {
    let mut doc = Doc::new("word".to_owned());
    doc.select_all();
    assert_eq!(plan(&doc, "("), Plan::Leave);
}

#[test]
fn backspace_inside_an_empty_pair_takes_both_halves() {
    assert!(deletes_pair(&doc("()", 1)));
    assert!(deletes_pair(&doc("a[]b", 2)));
    assert!(!deletes_pair(&doc("()", 0)), "nothing before the pair");
    assert!(!deletes_pair(&doc("(x)", 2)), "the pair is not empty");
    assert!(!deletes_pair(&doc("( )", 2)), "a space is still content");
}
#[test]
fn debug_chars() {
    let d = doc("foo", 0);
    eprintln!(
        "caret {} len {} next0 {} slice {:?}",
        d.caret(),
        d.len(),
        d.next_char(0),
        d.slice(0, d.next_char(0))
    );
    let d2 = doc("()", 1);
    eprintln!(
        "caret {} next1 {} slice {:?}",
        d2.caret(),
        d2.next_char(1),
        d2.slice(1, d2.next_char(1))
    );
}
