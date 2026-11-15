use super::*;

fn doc(text: &str) -> Doc {
    Doc::new(text.to_owned())
}

#[test]
fn a_section_ends_at_the_next_heading_of_the_same_level() {
    let text = "# one\ntext\n## two\ntext\ntext\n## three\nlast\n";
    let scan = |row: usize| heading_end(&doc(text), row);
    // Rows: 0 `# one`, 1 text, 2 `## two`, 3 text, 4 text, 5 `## three`, 6 last.
    assert_eq!(scan(0), Some(8), "a level-one section runs over deeper headings to the end");
    assert_eq!(scan(2), Some(5), "a level-two section stops at the next level two");
    assert_eq!(scan(5), Some(8), "the last section runs to the end of the file");
    assert_eq!(scan(1), None, "prose opens nothing");
}

#[test]
fn a_deeper_heading_belongs_to_the_section() {
    let text = "## a\n### a.1\ntext\n## b\n";
    let scan = |row: usize| heading_end(&doc(text), row);
    assert_eq!(scan(0), Some(3), "the ### heading is part of ## a");
    assert_eq!(scan(1), Some(3), "and the ### section ends at the next ## too");
}

#[test]
fn a_heading_inside_a_fence_is_not_the_end() {
    let text = "# a\n```sh\n# not a heading\necho hi\n```\nstill a\ntext\n# b\n";
    assert_eq!(heading_end(&doc(text), 0), Some(7));
}

#[test]
fn seven_hashes_and_a_bare_hash_without_a_space_are_prose() {
    assert_eq!(heading_level("####### x"), None);
    assert_eq!(heading_level("#x"), None);
    assert_eq!(heading_level("### "), Some(3));
    assert_eq!(heading_level("  ## indented"), Some(2));
}
