use super::*;

#[test]
fn the_first_strong_character_sets_the_direction() {
    // A Hebrew paragraph that opens with one English word is still a Hebrew paragraph, and the
    // rule is first, not majority.
    assert_eq!(direction_of("hello שלום"), Direction::Ltr);
    assert_eq!(direction_of("שלום hello"), Direction::Rtl);
    // Arabic is strong right to left too, and its letters are a different class (AL).
    assert_eq!(direction_of("مرحبا بالعالم"), Direction::Rtl);
}

#[test]
fn a_paragraph_with_no_letters_is_left_to_right() {
    // P3's default: numbers, punctuation and spaces decide nothing.
    assert_eq!(direction_of("123 !!! ..."), Direction::Ltr);
    assert_eq!(direction_of(""), Direction::Ltr);
    assert_eq!(direction_of("   "), Direction::Ltr);
}

#[test]
fn an_explicit_mark_beats_the_text_after_it() {
    // RLM (U+200F) is a strong right-to-left character, LRM (U+200E) a strong left-to-right one:
    // that is what they are for, and a reader who typed one means it.
    assert_eq!(direction_of("\u{200f}hello"), Direction::Rtl);
    assert_eq!(direction_of("\u{200e}שלום"), Direction::Ltr);
}

#[test]
fn a_right_to_left_paragraph_is_drawn_backwards() {
    let visual = reorder("שלום").expect("a pure Hebrew word is reorderable");
    assert_eq!(visual, "םולש");
}

#[test]
fn a_number_inside_the_paragraph_keeps_reading_left_to_right() {
    // Level 2: the digits stay in reading order even though everything around them is reversed.
    let visual = reorder("שלום 123 שלום").expect("a pure Hebrew line with digits");
    assert_eq!(visual, "םולש 123 םולש");
    // Separators inside the number belong to it, so "1,234" is not torn apart and not reversed.
    let source = "מספר 1,234 סוף";
    let visual = reorder(source).expect("a number with a separator");
    assert!(visual.contains("1,234"), "the number kept its order: {visual}");
    assert_eq!(visual.chars().count(), source.chars().count(), "no character was lost or added");
    // Everything else really did move: the last letter of the source is drawn first.
    assert_eq!(visual.chars().next(), source.chars().last(), "the last character is drawn first");
}

#[test]
fn a_paragraph_with_a_latin_word_is_left_for_the_mixed_pass() {
    // Pure or nothing: this is the line between P1.5a and P1.5b, and it is stated here so the
    // boundary is a test and not a comment.
    assert_eq!(reorder("שלום hello"), None);
    assert_eq!(reorder("hello"), None);
    assert!(!is_pure_rtl("שלום hello"));
    assert!(is_pure_rtl("שלום 123!"));
    // Punctuation and digits are not strong, so they do not make a paragraph mixed.
    assert_eq!(reorder("123"), None, "a paragraph with no letters has nothing to reverse");
}

#[test]
fn a_latin_line_is_one_left_to_right_run() {
    let runs = visual_runs("hello world");
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].range, 0..11);
    assert!(!runs[0].rtl());
}

#[test]
fn a_hebrew_line_is_one_right_to_left_run() {
    let text = "שלום עולם";
    let runs = visual_runs(text);
    assert_eq!(runs.len(), 1);
    assert!(runs[0].rtl());
    assert_eq!(runs[0].range, 0..text.len());
}

#[test]
fn arabic_is_one_right_to_left_run() {
    let runs = visual_runs("مرحبا بالعالم");
    assert_eq!(runs.len(), 1);
    assert!(runs[0].rtl());
}

#[test]
fn a_latin_word_inside_a_hebrew_line_is_drawn_first() {
    // The paragraph runs right to left, so visually the Hebrew word is at the right and the
    // Latin word to its left: the Latin word is the first run in drawing order.
    let text = "שלום hello";
    let runs = visual_runs(text);
    assert!(runs.len() >= 2, "{runs:?}");
    let first = &runs[0];
    assert!(!first.rtl());
    assert_eq!(text[first.range.clone()].trim(), "hello");
    let hebrew = runs.iter().rev().find(|run| run.rtl()).expect("a Hebrew run");
    assert!(text[hebrew.range.clone()].contains('ש'));
}

#[test]
fn a_number_keeps_its_digits_in_reading_order() {
    // Level 2 puts the number back left to right inside a right-to-left line, so "123" must not
    // reach the shaper as "321".
    let text = "שלום 123";
    let runs = visual_runs(text);
    let digits = runs
        .iter()
        .find(|run| text[run.range.clone()].contains("123"))
        .expect("a run holding the number");
    assert_eq!(text[digits.range.clone()].trim(), "123");
}
