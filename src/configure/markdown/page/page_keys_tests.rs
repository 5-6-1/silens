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

fn key(
    key: egui::Key, source: &str, caret: usize, literal: Option<std::ops::Range<usize>>,
) -> Vec<crate::configure::Command> {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 700.0))),
        events: vec![egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::default(),
        }],
        ..Default::default()
    };
    let mut out = Vec::new();
    crate::test_frame::run(&ctx, input, |ui| {
        out = super::keystrokes(ui, source, source, caret, caret..caret, caret, literal.clone());
    });
    out
}

#[test]
fn a_backspace_inside_a_word_drawn_as_written_takes_one_star() {
    // `**a**` is on screen as characters because it is being typed, so the stars are visible and
    // one key takes one of them — not the whole word.
    let source = "**a**";
    match key(egui::Key::Backspace, source, 5, Some(0..5)).as_slice() {
        [crate::configure::Command::Edit { span, text, .. }] => {
            assert_eq!(span, &(4..5));
            assert_eq!(text, "");
        }
        other => panic!("one star, not the word: {other:?}"),
    }
}

#[test]
fn a_backspace_outside_the_word_drawn_as_written_still_takes_its_marks() {
    // The same word, once rendered: the stars are gone from the page, so the key takes a letter
    // and the marks go with it.
    let source = "**a**";
    match key(egui::Key::Backspace, source, 5, None).as_slice() {
        [crate::configure::Command::Edit { span, text, .. }] => {
            assert_eq!(span, &(0..5));
            assert_eq!(text, "");
        }
        other => panic!("the whole mark goes with its only letter: {other:?}"),
    }
}
