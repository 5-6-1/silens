//! Invariants of the configuration registry.
//!
//! They are registry-level on purpose: the menu, the saved typography and the saved
//! session all key off the configuration name and its aspect, so those two properties
//! have to hold for every entry added later.

#[cfg(test)]
use crate::configure::Aspect;
use crate::{CONFIGURES, PLAIN_CONFIG};
use just_open::types::document::Document;

#[test]
fn every_configuration_has_a_unique_name() {
    // The name is the identity a reader picks from a menu and the key typography is
    // saved under, so two configurations may not share one.
    let mut names: Vec<&str> = CONFIGURES.iter().map(|configure| configure.name()).collect();
    names.sort_unstable();
    let mut unique = names.clone();
    unique.dedup();
    assert_eq!(names, unique, "duplicate configuration names: {names:?}");
}

#[test]
fn every_render_configuration_supplies_a_renderer() {
    // A render configuration with no renderer would show an empty body under the render
    // side's name.
    let doc = Document::untitled();
    for configure in CONFIGURES.iter() {
        if configure.aspect() != Aspect::Render {
            continue;
        }
        assert!(
            configure.render(&doc).is_some(),
            "{} claims the render side but returns no renderer",
            configure.name()
        );
    }
}

#[test]
fn the_plain_text_configuration_is_the_edit_side() {
    // `.txt` has no renderer, so it has no render side: that is the case the whole
    // aspect model exists for.
    assert_eq!(CONFIGURES[PLAIN_CONFIG].aspect(), Aspect::Edit);
    assert!(CONFIGURES[PLAIN_CONFIG].admits(Some("txt")));
    assert!(
        !CONFIGURES
            .iter()
            .any(|configure| configure.aspect() == Aspect::Render && configure.admits(Some("txt"))),
        "plain text must not offer a render configuration"
    );
}
