//! Every icon has exactly one name, and it is the kind of word a person can type and read.

use super::*;
use std::collections::BTreeSet;

#[test]
fn every_glyph_has_a_distinct_name_that_reads_like_a_word() {
    let mut seen = BTreeSet::new();
    for glyph in ALL {
        let name = glyph.name();
        assert!(seen.insert(name), "{name} is used twice");
        assert!(!name.is_empty());
        assert!(
            name.chars().all(|c| c.is_ascii_lowercase() || c == '-'),
            "{name} is not lower-case words joined by '-'"
        );
        assert!(!name.starts_with('-') && !name.ends_with('-'), "{name} has a loose dash");
    }
}

/// The list is what `--cmd icons` reports, so it must hold every variant: a glyph left out of
/// `ALL` is an icon a caller cannot name.
#[test]
fn the_list_covers_the_whole_set() {
    assert_eq!(ALL.len(), 33, "add the new glyph to ALL and to name()");
    let names: Vec<&str> = ALL.iter().map(|glyph| glyph.name()).collect();
    for expected in ["undo", "fold", "theme", "check", "refresh"] {
        assert!(names.contains(&expected), "{expected} missing");
    }
}
