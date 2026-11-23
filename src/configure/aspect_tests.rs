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
        if !configure.aspect().renders() {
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
            .any(|configure| configure.aspect().renders() && configure.admits(Some("txt"))),
        "plain text must not offer a render configuration"
    );
}

#[test]
fn a_both_configuration_presents_each_side_and_owns_neither_by_accident() {
    // `Both` is not "matches everything": a stored pick of it is only accepted on a side it
    // really has, or a slide would open as a Markdown page.
    assert!(Aspect::Both.renders() && Aspect::Both.edits());
    assert!(Aspect::Both.presents(Aspect::Render) && Aspect::Both.presents(Aspect::Edit));
    assert!(Aspect::Both.presents(Aspect::Both));
    assert!(!Aspect::Render.presents(Aspect::Both) && !Aspect::Edit.presents(Aspect::Both));
    assert!(Aspect::Render.renders() && !Aspect::Render.edits());
    assert!(Aspect::Edit.edits() && !Aspect::Edit.renders());
}

#[test]
fn markdown_owns_both_sides_of_a_markdown_file() {
    // One name for the page and the source: that is what lets the formatting bar belong to the
    // configuration while the command rewrites the same document's bytes.
    let (markdown, plain) = ("Markdown", CONFIGURES[PLAIN_CONFIG].name());
    let markdown = CONFIGURES
        .iter()
        .position(|configure| configure.name() == markdown)
        .expect("the markdown configuration");
    assert_eq!(CONFIGURES[markdown].aspect(), Aspect::Both);
    // A `.md` still opens on its source under the configuration that only edits, so the reader
    // is not dropped into a page they did not ask for.
    let dir = std::env::temp_dir().join("just-open-aspect");
    std::fs::create_dir_all(&dir).expect("a place for the fixture");
    let path = dir.join("aspect.md");
    std::fs::write(&path, "# t\n").expect("the fixture");
    let mut app = crate::App::new();
    app.tabs.clear();
    app.state.clear();
    app.tabs.push(Document::open(path).expect("a fixture to open"));
    assert_eq!(app.mode, crate::Mode::Edit);
    assert_eq!(CONFIGURES[app.resolved_config()].name(), plain);
    // Picking Markdown records it on both sides, so the page and the source carry one name.
    let chosen = CONFIGURES
        .iter()
        .position(|configure| configure.name() == "Markdown")
        .expect("the markdown configuration");
    let index = app.reload_for_config(chosen);
    assert!(CONFIGURES[index].aspect().edits() && CONFIGURES[index].aspect().renders());
}
#[test]
fn a_configuration_that_renders_asks_for_the_plain_key_table() {
    // The mode's normal-state keys are for plain text, so a configuration that paints its own page
    // says so through the trait instead of the shell matching its name.
    let markdown = CONFIGURES.iter().position(|c| c.name() == "Markdown").expect("markdown entry");
    assert_eq!(
        CONFIGURES[markdown].key_mode(),
        Some(crate::settings::KeyMode::Normal),
        "a rendered page edits the way every editor does"
    );
    assert_eq!(
        CONFIGURES[PLAIN_CONFIG].key_mode(),
        None,
        "the plain configuration leaves the choice to the reader's setting"
    );
}

#[test]
fn the_text_body_does_not_know_any_configuration_by_name() {
    // Phase 2 turns this into a registry-wide guard; until the Markdown page moves into its own
    // module, holding the line here is what keeps the shell from matching a name again.
    let body = include_str!("plain/body.rs");
    assert!(!body.contains("\"Markdown\""), "the body must ask the trait, not the name");
}

/// The renderer path draws whatever the configuration handed it; whether the tab has a buffer is a
/// property of the configuration being editable, and the shell settles it before it picks a body.
#[test]
fn the_renderer_path_has_no_buffer_knowledge() {
    let renderer = include_str!("../app/view/render/renderer.rs");
    assert!(
        !renderer.contains("ensure_buffer"),
        "the buffer belongs to the edit side, not to the renderer"
    );
}

/// The menu bar reserves the middle slot and runs what comes back; it must not decide which
/// configuration has document commands.
#[test]
fn the_menu_bar_asks_the_configuration_for_its_commands() {
    let menu = include_str!("../app/ui/menu.rs");
    assert!(menu.contains("document_tools"), "the slot comes from the trait");
    assert!(
        !menu.contains("is_markdown_config"),
        "the shell must not match a configuration by name"
    );
}

/// The formatting strip belongs to the configuration that has the formats: it draws its own buttons
/// where its own `format` module lives, and the shell keeps no copy of it.
#[test]
fn the_formatting_strip_lives_with_the_markdown_configuration() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    assert!(root.join("src/configure/markdown/toolbar.rs").is_file());
    assert!(
        !root.join("src/app/ui/markdown_toolbar.rs").exists(),
        "the strip moved out of the shell"
    );
}

/// The link dialog and the formatting commands belong to the configuration that owns links and
/// formats; the shell keeps no `markdown_` module and no name test of its own.
#[test]
fn the_link_dialog_lives_with_the_markdown_configuration() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    assert!(root.join("src/configure/markdown/side.rs").is_file());
    assert!(
        !root.join("src/app/view/markdown_side.rs").exists(),
        "the dialog moved out of the shell"
    );
    assert!(
        !root.join("src/app/ui/markdown_toolbar.rs").exists(),
        "the shell keeps no markdown toolbar"
    );
}

/// The law in one test: the shell may not ask which configuration it is looking at. A name test is
/// how every regression in this area started, so the guard looks for the shape rather than the word.
#[test]
fn the_shell_never_compares_a_configuration_name() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut offenders = Vec::new();
    collect(&root.join("src/app"), &mut offenders);
    assert!(
        offenders.is_empty(),
        "the shell must not branch on a configuration name: {offenders:?}"
    );

    fn collect(dir: &std::path::Path, offenders: &mut Vec<String>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                collect(&path, offenders);
                continue;
            }
            if path.extension().and_then(|e| e.to_str()) != Some("rs") {
                continue;
            }
            if path.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.ends_with("_tests.rs")) {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            for (line, body) in text.lines().enumerate() {
                if body.contains("== \"Markdown\"") || body.contains("!= \"Markdown\"") {
                    offenders.push(format!("{}:{}", path.display(), line + 1));
                }
            }
        }
    }
}
