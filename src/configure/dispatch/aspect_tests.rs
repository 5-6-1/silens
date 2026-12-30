//! Invariants of the configuration registry.
//!
//! They are registry-level on purpose: the menu, the saved typography and the saved
//! session all key off the configuration name and its aspect, so those two properties
//! have to hold for every entry added later.

#[cfg(test)]
use crate::configure::Aspect;
use crate::{CONFIGURES, PLAIN_CONFIG};
use silens::types::document::Document;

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

/// The shell copies the tab's text for a configuration only when it says it reads it, so a page
/// that starts reading `View::source` without saying so would render an empty page. The three
/// pages below lay text out themselves; the rest draw the document.
#[test]
fn only_the_pages_that_lay_text_out_ask_for_a_copy() {
    let asking: Vec<&str> = CONFIGURES
        .iter()
        .filter(|configure| configure.reads_source())
        .map(|configure| configure.name())
        .collect();
    assert_eq!(asking, vec!["Markdown", "表格", "JSON"]);
}

#[test]
fn every_render_configuration_supplies_a_renderer() {
    // Every configuration draws a body: read-only is a parameter, not a configuration without one.
    let doc = Document::untitled();
    for configure in CONFIGURES.iter() {
        assert!(
            configure.render(&doc).is_some(),
            "{} returns no renderer, so it has no body",
            configure.name()
        );
    }
}

#[test]
fn the_plain_text_configuration_is_the_edit_side() {
    // Plain text is edited in place; the body is the shared text viewer.
    assert_eq!(CONFIGURES[PLAIN_CONFIG].aspect(), Aspect::Edit);
    assert!(CONFIGURES[PLAIN_CONFIG].admits(Some("txt")));
    assert!(
        CONFIGURES
            .iter()
            .filter(|configure| configure.admits(Some("txt")))
            .all(|configure| configure.aspect().edits()),
        "a text file is always an editable document"
    );
}

#[test]
fn an_editable_configuration_also_renders_and_a_read_only_one_does_not_edit() {
    // Two properties and no third: every configuration draws a body, and only an editable one can
    // be changed.
    assert!(Aspect::Render.renders() && !Aspect::Render.edits());
    assert!(Aspect::Edit.renders() && Aspect::Edit.edits());
    assert!(Aspect::Render.presents(Aspect::Render));
    assert!(!Aspect::Render.presents(Aspect::Edit));
    assert!(Aspect::Edit.presents(Aspect::Render) && Aspect::Edit.presents(Aspect::Edit));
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
    assert_eq!(CONFIGURES[markdown].aspect(), Aspect::Edit);
    // A `.md` still opens on its source under the configuration that only edits, so the reader
    // is not dropped into a page they did not ask for.
    let dir = std::env::temp_dir().join("silens-aspect");
    std::fs::create_dir_all(&dir).expect("a place for the fixture");
    let path = dir.join("aspect.md");
    std::fs::write(&path, "# t\n").expect("the fixture");
    let mut app = crate::App::new();
    app.tabs.clear();
    app.state.clear();
    app.tabs.push(Document::open(path).expect("a fixture to open"));
    assert_eq!(app.mode, crate::Mode::Edit);
    // A `.md` resolves to the configuration that admits it: one name, and it is an editor.
    let resolved = crate::configure::configure(app.resolved_config());
    assert_eq!(resolved.name(), CONFIGURES[markdown].name());
    assert!(resolved.aspect().edits() && resolved.aspect().renders());
    assert_ne!(resolved.name(), plain);
}
#[test]
fn only_the_plain_text_views_leave_the_key_mode_to_the_reader() {
    // The mode's normal-state keys are for editing bytes. A page — a rendered document, a grid, a
    // tree, a picture, a hex dump — cannot honour `d` or `x`, so it edits the way every editor does
    // and says so here instead of the shell matching its name. Handing the mode to a page was the
    // reason a Helix setting left `NOR` on the strip of a Markdown page and swallowed its letters.
    for configure in CONFIGURES {
        let plain = configure.name() == "默认";
        let expected = if plain { None } else { Some(crate::settings::KeyMode::Normal) };
        assert_eq!(
            configure.key_mode(),
            expected,
            "`{}` reports the wrong key mode",
            configure.name()
        );
    }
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
    let body = include_str!("../../app/view/render/body_dispatch.rs");
    assert!(!body.contains("\"Markdown\""), "the body must ask the trait, not the name");
    assert!(
        !body.contains("mem::replace") && !body.contains("mem::take"),
        "the text body borrows the document tool's state instead of taking it"
    );
}

/// The text view is a tool the shell hands to the renderer, never a callback the renderer asks the
/// host to run for it. A callback would put the shell back in charge of which body is drawn.
#[test]
fn the_text_body_is_not_a_host_callback() {
    let host = include_str!("host.rs");
    assert!(!host.contains("plain_text_body"), "the host must not draw the text body");
    let traits = include_str!("traits.rs");
    assert!(!traits.contains("plain_text_body"), "renderers draw the text tool, not a host hook");
    assert!(!include_str!("../plain/render.rs").contains("plain_text_body"));
    assert!(!include_str!("../markdown/mod.rs").contains("plain_text_body"));
}

/// The settings form is a tool the shell hands to the renderer, never a callback the renderer asks
/// the host to run for it.
#[test]
fn the_settings_form_is_a_tool_not_a_host_callback() {
    let host = include_str!("host.rs");
    assert!(!host.contains("settings_body"), "the host must not draw the settings form");
    let traits = include_str!("traits.rs");
    assert!(!traits.contains("settings_body"), "renderers draw the form tool, not a host hook");
    assert!(!include_str!("../../app/view/layout/host.rs").contains("settings_body"));
    assert!(!include_str!("settings_config.rs").contains("settings_body"));
    assert!(
        !include_str!("conf_form.rs").contains("\"设置\""),
        "the form tool names no configuration"
    );
    let dispatch = include_str!("../../app/view/render/body_dispatch.rs");
    assert!(dispatch.contains("wants_conf_form"), "the shell asks the renderer for the form tool");
    assert!(dispatch.contains("show_conf_form"), "the shell draws the form in its own slot");
    assert!(
        !include_str!("../../app/ui/settings_page/settings_page.rs")
            .contains("mem::take(&mut self.settings_page)"),
        "the form page state is borrowed, never moved out for a frame"
    );
}

#[test]
fn the_shell_has_one_body_path() {
    // One dispatch: the configuration draws, and the shell keeps only the empty state, a directory
    // and the page fallback. `editor_body`/`text_body` were the second and third paths.
    let dispatch = include_str!("../../app/view/render/render.rs");
    assert!(dispatch.contains("body_from_the_configuration"), "the configuration draws the body");
    assert!(!dispatch.contains("editor_body"), "no second body path in the dispatch");
    let editor = include_str!("../../app/edit/document/editor.rs");
    assert!(!editor.contains("fn editor_body"), "the editor no longer picks a body");
}

/// The shell must not know one configuration by name or by module: a capability is on the trait, so
/// `app/` may not mention Markdown at all. Test modules inside a file are exempt — they name the
/// configuration to check it, which is exactly what a test is for.
#[test]
fn the_shell_names_no_configuration_module() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/app");
    let mut offenders = Vec::new();
    let mut stack = vec![root];
    while let Some(directory) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&directory) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let name = path.file_name().and_then(|name| name.to_str()).unwrap_or_default();
            if !name.ends_with(".rs") || name.ends_with("_tests.rs") {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else { continue };
            let code = match text.find("#[cfg(test)]") {
                Some(at) => &text[..at],
                None => text.as_str(),
            };
            if code.contains("\"Markdown\"") || code.contains("markdown_") {
                offenders.push(path.display().to_string());
            }
        }
    }
    assert!(offenders.is_empty(), "the shell names Markdown in: {offenders:?}");
}

/// The renderer path draws whatever the configuration handed it; whether the tab has a buffer is a
/// property of the configuration being editable, and the shell settles it before it picks a body.
#[test]
fn the_renderer_path_has_no_buffer_knowledge() {
    let renderer = include_str!("../../app/view/render/renderer.rs");
    assert!(
        !renderer.contains("ensure_buffer"),
        "the buffer belongs to the edit side, not to the renderer"
    );
}

/// The menu bar reserves the middle slot and runs what comes back; it must not decide which
/// configuration has document commands.
#[test]
fn the_menu_bar_asks_the_configuration_for_its_commands() {
    let menu = include_str!("../../app/ui/menus/menu.rs");
    // The slot moved into its own file when the strip was centred; both halves are still the
    // shell asking the trait rather than naming a configuration.
    let strip = include_str!("../../app/ui/menus/menu_strip.rs");
    assert!(
        menu.contains("document_tools") || strip.contains("document_tools"),
        "the slot comes from the trait"
    );
    assert!(
        !menu.contains("is_markdown_config") && !strip.contains("is_markdown_config"),
        "the shell must not match a configuration by name"
    );
}

/// The formatting strip belongs to the configuration that has the formats: it draws its own buttons
/// where its own `format` module lives, and the shell keeps no copy of it.
#[test]
fn the_formatting_strip_lives_with_the_markdown_configuration() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    assert!(root.join("src/configure/markdown/document/toolbar.rs").is_file());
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
    assert!(root.join("src/configure/markdown/inline/side.rs").is_file());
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

/// The configuration layer is being weaned off `crate::app`. Keep the remaining set from growing
/// and forbid the old shell hooks from reappearing while the larger domain moves are in progress.
#[test]
fn configuration_layer_reverse_dependencies_do_not_grow() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    collect(&root.join("src/configure"), &mut files);
    files.sort();
    assert!(
        files.len() <= 14,
        "a new configure file started depending on crate::app (baseline 14): {files:?}"
    );

    let mut forbidden = Vec::new();
    for file in &files {
        let Ok(text) = std::fs::read_to_string(file) else {
            continue;
        };
        for hook in ["plain_session_handle(", "render_as_mut("] {
            if text.contains(hook) {
                forbidden.push(format!("{}: {hook}", file.display()));
            }
        }
    }
    assert!(forbidden.is_empty(), "removed shell hooks returned: {forbidden:?}");

    fn collect(dir: &std::path::Path, files: &mut Vec<std::path::PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                collect(&path, files);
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
            // Tests embedded in a production file may still name old paths; only production
            // lines count towards the dependency budget.
            let production = text.split("#[cfg(test)]").next().unwrap_or("");
            if production.contains("crate::app") {
                files.push(path);
            }
        }
    }
}
