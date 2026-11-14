use crate::app::complete_words::keywords;

/// The words of a language, as a list.
fn words(hint: &str) -> Vec<&'static str> {
    keywords(hint).split_whitespace().collect()
}

#[test]
fn rust_offers_its_own_words() {
    let rust = words("rs");
    assert!(rust.contains(&"impl"));
    assert!(rust.contains(&"where"));
}

#[test]
fn a_language_nobody_listed_offers_nothing() {
    assert!(words("md").is_empty());
    assert!(words("").is_empty());
}

#[test]
fn no_table_repeats_a_word() {
    for suffix in ["rs", "py", "js", "ts", "java", "c", "cpp", "cs", "go", "rb", "lua", "sh"] {
        let mut seen = words(suffix);
        seen.sort_unstable();
        let before = seen.len();
        seen.dedup();
        assert_eq!(before, seen.len(), "{suffix} repeats a word");
    }
}

#[test]
fn every_word_is_typeable() {
    for suffix in ["rs", "py", "js", "java", "go", "sql", "css"] {
        for word in words(suffix) {
            assert!(
                word.chars().all(|character| character.is_alphanumeric() || character == '_'),
                "{suffix}: {word:?}"
            );
            assert!(word.chars().count() >= 2, "{suffix}: {word:?}");
        }
    }
}

#[test]
fn the_same_hint_always_gives_the_same_words() {
    assert_eq!(keywords("rs"), keywords("rs"));
    assert!(keywords("rs").contains("impl"));
    assert!(keywords("py").contains("lambda"));
}
