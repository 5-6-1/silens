use super::{Answer, backspace, delete, selection};

fn edited(answer: Answer) -> Option<(std::ops::Range<usize>, String)> {
    match answer {
        Answer::Edit(span, text) => Some((span, text)),
        _ => None,
    }
}

fn back(source: &str, at: usize) -> Option<(std::ops::Range<usize>, String)> {
    edited(backspace(source, at))
}

fn forward(source: &str, at: usize) -> Option<(std::ops::Range<usize>, String)> {
    edited(delete(source, at))
}

#[test]
fn a_backspace_at_the_end_of_a_bold_word_takes_its_letter() {
    // `**ab**`, caret after the last star: the star is not on screen, so the key takes `b`.
    let (span, _) = back("**ab**", 6).expect("a letter, not a star");
    assert_eq!(&"**ab**"[span], "b");
}

#[test]
fn a_letter_with_a_neighbour_behind_it_is_an_ordinary_key() {
    // `**ab**` at the end of the text: `b` has `a` before it, so the word survives its loss.
    assert!(matches!(backspace("**ab**", 4), Answer::Ordinary));
}

#[test]
fn the_last_letter_of_a_bold_word_takes_the_marks_with_it() {
    // `**a**` with only `a` left: the whole word goes, so no stray stars are left behind.
    let (span, text) = back("**a**", 4).expect("the whole word");
    assert_eq!(span, 0..5);
    assert!(text.is_empty());
}

#[test]
fn a_delete_at_the_first_of_two_letters_is_an_ordinary_key() {
    assert!(matches!(delete("**ab**", 2), Answer::Ordinary));
}

#[test]
fn a_delete_at_the_start_of_a_one_letter_word_takes_the_marks_too() {
    let (span, text) = forward("**a**", 2).expect("the whole word");
    assert_eq!(span, 0..5);
    assert!(text.is_empty());
}

#[test]
fn a_selection_of_the_letters_keeps_the_marks_around_them() {
    // `**abcdef**`, `abcd` selected: what is left is a bold `ef`, not a plain one.
    assert_eq!(selection("**abcdef**", &(2..6)), 2..6);
}

#[test]
fn a_selection_that_leaves_no_letter_takes_the_whole_word() {
    assert_eq!(selection("**abcdef**", &(2..8)), 0..10);
}

#[test]
fn prose_between_marks_is_an_ordinary_key() {
    assert!(matches!(backspace("a **bc** c", 6), Answer::Ordinary), "a letter is not a mark");
}

#[test]
fn a_link_keeps_its_brackets_for_the_reader_to_edit() {
    // `[a](b)`: the bracket after the word is the link's own syntax, revealed rather than eaten.
    assert!(matches!(backspace("[a](b)", 3), Answer::Ordinary));
}

#[test]
fn the_space_of_a_list_marker_belongs_to_the_marker() {
    // `- abc` with the caret after the marker: the key is the marker's, and answering here first
    // would swallow it, leaving `- abc` unchanged.
    assert!(matches!(backspace("- abc", 2), Answer::Ordinary), "the marker keeps its own key");
}
