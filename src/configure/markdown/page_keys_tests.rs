use super::*;

fn break_at(source: &str, caret: usize) -> (String, Option<std::ops::Range<usize>>) {
    let step = continuation(source, caret);
    (step.next, step.finished)
}

#[test]
fn enter_continues_a_bullet() {
    assert_eq!(break_at("- one", 5).0, "- ");
}

#[test]
fn enter_on_an_empty_bullet_ends_the_list() {
    assert_eq!(break_at("- ", 2), (String::new(), Some(0..2)));
}

#[test]
fn enter_counts_an_ordered_list_up() {
    assert_eq!(break_at("3. x", 4).0, "4. ");
}

#[test]
fn enter_opens_a_fresh_task_box() {
    assert_eq!(break_at("- [x] done", 10).0, "- [ ] ");
}

#[test]
fn the_indent_of_the_item_is_kept() {
    assert_eq!(break_at("  - deep", 8).0, "  - ");
}

#[test]
fn typing_into_prose_shows_only_the_typed_bytes_as_characters() {
    // The reader typed `xy` at the end of this line: the bold word must keep being bold.
    let source = "一 **粗** 二xy";
    let mut blocks = super::super::map::blocks(source);
    let at = source.len() - 2;
    crate::configure::markdown::literal::literal_span(&mut blocks, source, at..source.len());
    let runs: Vec<_> = blocks.iter().flat_map(|block| block.runs.iter()).collect();
    assert!(runs.iter().any(|run| run.text == "粗" && run.style == super::super::map::Style::Bold));
    assert!(
        runs.iter().any(|run| run.text == "xy" && run.style == super::super::map::Style::Plain)
    );
    // And the marks that were already rendered are still not on screen.
    assert!(!runs.iter().any(|run| run.text.contains("**")));
}

#[test]
fn the_character_typed_inside_a_link_is_not_part_of_it_yet() {
    // The reader is in the middle of a link's text. The character they just wrote has to show,
    // and it is not a link until 「刷新」 makes it one.
    let source = "[链x接](u)";
    let mut blocks = super::super::map::blocks(source);
    let at = source.find('x').expect("the typed byte");
    crate::configure::markdown::literal::literal_span(&mut blocks, source, at..at + 1);
    let runs: Vec<_> = blocks.iter().flat_map(|block| block.runs.iter()).collect();
    let typed = runs.iter().find(|run| run.text == "x").expect("the typed character");
    assert_eq!(typed.url, None, "the typo is not a link yet");
    assert!(
        runs.iter().any(|run| run.text == "链" && run.url.is_some()),
        "its neighbours still are"
    );
}

#[test]
fn the_marks_of_a_word_being_typed_are_characters() {
    // The reader just wrote `**a**` in one go. It is not bold yet: 「刷新」 decides that, and
    // rendering it early would decide a sentence they are still writing.
    let source = "**a**";
    let mut blocks = super::super::map::blocks(source);
    crate::configure::markdown::literal::literal_span(&mut blocks, source, 0..source.len());
    let runs: Vec<_> = blocks.iter().flat_map(|block| block.runs.iter()).collect();
    assert!(
        runs.iter().any(|run| run.text == "**a**" && run.style == super::super::map::Style::Plain),
        "the typed bytes are drawn as written: {runs:?}"
    );
    assert!(
        !runs.iter().any(|run| run.style == super::super::map::Style::Bold),
        "nothing of it is bold yet: {runs:?}"
    );
}

#[test]
fn a_word_written_before_the_edit_is_still_bold() {
    // A bold word the reader already wrote stays a bold word while they type after it.
    let source = "**粗体** 和x";
    let mut blocks = super::super::map::blocks(source);
    let at = source.len() - 1;
    crate::configure::markdown::literal::literal_span(&mut blocks, source, at..source.len());
    let runs: Vec<_> = blocks.iter().flat_map(|block| block.runs.iter()).collect();
    assert!(
        runs.iter().any(|run| run.text == "粗体" && run.style == super::super::map::Style::Bold),
        "the earlier word keeps its style: {runs:?}"
    );
}
