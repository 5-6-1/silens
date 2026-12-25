use super::*;

/// The configuration a tab shows before a rename: 默认, the universal fallback.
const PLAIN: usize = crate::PLAIN_CONFIG;

#[test]
fn a_name_that_keeps_its_suffix_keeps_its_configuration() {
    assert_eq!(kept(PLAIN, None, None), Some(PLAIN));
    assert_eq!(kept(PLAIN, Some("md"), Some("md")), Some(PLAIN));
}

#[test]
fn a_new_suffix_keeps_the_same_configuration_when_it_still_applies() {
    // 默认 admits every suffix, so `note` -> `note.md` stays 默认 instead of turning into Markdown.
    assert_eq!(kept(PLAIN, None, Some("md")), Some(PLAIN));
}

#[test]
fn a_configuration_that_does_not_apply_to_the_new_suffix_is_not_forced() {
    // Markdown does not present `.txt`, so the tab falls back to what the new name asks for.
    let markdown = CONFIGURES
        .iter()
        .position(|configure| configure.name() == "Markdown")
        .expect("Markdown is a configuration");
    assert_eq!(kept(markdown, Some("md"), Some("txt")), None);
}

#[test]
fn the_same_configuration_under_a_new_suffix_is_still_that_configuration() {
    // Markdown presents `markdown` as well as `md`: renaming between them changes nothing.
    let markdown = CONFIGURES
        .iter()
        .position(|configure| configure.name() == "Markdown")
        .expect("Markdown is a configuration");
    assert_eq!(kept(markdown, Some("md"), Some("markdown")), Some(markdown));
}
