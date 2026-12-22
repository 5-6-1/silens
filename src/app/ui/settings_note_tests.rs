use super::{Look, Word, segments};

fn word(text: &str, look: Look) -> Word {
    Word { text: text.to_owned(), look }
}

#[test]
fn inline_emphasis_code_and_links_become_runs_that_keep_the_prose() {
    let words =
        segments("Plain **bold** and *soft*, `code`, and [the guide](https://example.com/guide).");
    assert_eq!(
        words,
        vec![
            word("Plain ", Look::Plain),
            word("bold", Look::Bold),
            word(" and ", Look::Plain),
            word("soft", Look::Italic),
            word(", ", Look::Plain),
            word("code", Look::Code),
            word(", and ", Look::Plain),
            word("the guide", Look::Link("https://example.com/guide".to_owned())),
            word(".", Look::Plain),
        ]
    );
    let prose: String = words.iter().map(|word| word.text.as_str()).collect();
    assert_eq!(prose, "Plain bold and soft, code, and the guide.");
}

#[test]
fn plain_notes_have_no_markup_and_broken_markup_is_left_for_the_reader_to_see() {
    assert_eq!(
        segments("Changes apply immediately."),
        vec![word("Changes apply immediately.", Look::Plain)]
    );
    assert_eq!(
        segments("An **unfinished thought"),
        vec![word("An **unfinished thought", Look::Plain)]
    );
}

#[test]
fn runs_of_the_same_look_join_and_line_breaks_are_spaces() {
    assert_eq!(
        segments("a **b *c*** d\nnext"),
        vec![word("a ", Look::Plain), word("b c", Look::Bold), word(" d next", Look::Plain),]
    );
}
