//! Guards that keep the configuration layer independent of the shell.

/// No configuration file may reach into the shell. A new file must not join this list.
const ALLOWED_REVERSE_DEPENDENCIES: &[&str] = &[];

/// Keep the remaining reverse dependencies from growing and forbid the old shell hooks from
/// reappearing while the larger domain moves are in progress.
#[test]
fn configuration_layer_reverse_dependencies_do_not_grow() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    collect(&root.join("src/configure"), &mut files);
    files.sort();
    assert!(files.is_empty(), "configure files started depending on crate::app again: {files:?}");
    let mut unexpected = Vec::new();
    for file in &files {
        let relative = file.strip_prefix(root).unwrap_or(file).to_string_lossy().replace('\\', "/");
        if !ALLOWED_REVERSE_DEPENDENCIES.contains(&relative.as_str()) {
            unexpected.push(relative);
        }
    }
    assert!(
        unexpected.is_empty(),
        "configure files outside the reverse-dependency allowlist: {unexpected:?}"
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
            if path.extension().and_then(|e| e.to_str()) != Some("rs")
                || path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.ends_with("_tests.rs"))
            {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            let production = text.split("#[cfg(test)]").next().unwrap_or("");
            if production.contains("crate::app") {
                files.push(path);
            }
        }
    }
}

/// P0-8: the temporary `SharedSession` handle is gone; the session lives in the configuration
/// instance that owns the tab. Neither the alias nor the old egui slot may return.
#[test]
fn the_shared_session_handle_does_not_return() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    collect_sources(&root.join("src"), &mut files);
    let mut holders = Vec::new();
    for path in files {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let relative =
            path.strip_prefix(root).unwrap_or(&path).to_string_lossy().replace('\\', "/");
        // Scan the whole file: `#[cfg(test)]` also marks individual test-only items
        // (imports, methods) rather than only a trailing test module.
        if text.contains("SharedSession") {
            holders.push(relative);
        }
    }
    holders.sort();
    assert!(holders.is_empty(), "the temporary SharedSession alias returned: {holders:?}");
}

/// P0-9: the neutral viewer asks the shell to run input and nothing else. The old wide
/// `ViewHooks` trait must not return, and the drawing it used to forward stays in `crate::view`.
#[test]
fn the_viewer_asks_the_shell_only_to_run_input() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for gone in [
        "src/view/view_hooks.rs",
        "src/app/view/glide/viewer_caret.rs",
        "src/app/view/render/viewer_lsp.rs",
        "src/app/view/viewer_input/viewer_selection.rs",
        "src/app/view/layout/view_snapshot.rs",
    ] {
        assert!(!root.join(gone).exists(), "{gone} came back; drawing belongs to crate::view");
    }
    let input = std::fs::read_to_string(root.join("src/view/view_input.rs")).unwrap();
    assert!(input.contains("trait ViewInput"), "the one remaining hook is ViewInput");
    assert!(!input.contains("ViewHooks"), "the wide ViewHooks trait came back");
    assert_eq!(
        input.matches("fn ").count(),
        1,
        "ViewInput must stay the single run_input hook: {input}"
    );
    for drawn in ["viewer_selection.rs", "viewer_caret.rs", "viewer_lsp.rs", "viewer_overlay.rs"] {
        assert!(
            root.join("src/view").join(drawn).is_file(),
            "{drawn} must stay in crate::view, not move back under src/app"
        );
    }
    let viewer = std::fs::read_to_string(root.join("src/view/viewer.rs")).unwrap();
    assert!(!viewer.contains("ViewHooks"), "viewer still reaches the shell through ViewHooks");
}

fn collect_sources(dir: &std::path::Path, files: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().and_then(|n| n.to_str()) != Some("tests") {
                collect_sources(&path, files);
            }
            continue;
        }
        let is_test =
            path.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.ends_with("_tests.rs"));
        if path.extension().and_then(|e| e.to_str()) == Some("rs") && !is_test {
            files.push(path);
        }
    }
}

#[test]
fn interactive_lsp_state_lives_in_the_tab_session() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let session = std::fs::read_to_string(root.join("src/lsp/session.rs")).unwrap();
    for field in [
        "pub(crate) popup:",
        "pub(crate) completion_request:",
        "pub(crate) signature:",
        "pub(crate) rename:",
        "pub(crate) snippet:",
        "pub(crate) hover_card:",
    ] {
        assert!(session.contains(field), "LspSession must own {field}");
    }
    let tab = std::fs::read_to_string(root.join("src/app/edit/storage/tab_state.rs")).unwrap();
    assert!(
        tab.contains("pub(crate) lsp: crate::lsp::LspSession"),
        "each tab instance must own its language session"
    );
    let host = std::fs::read_to_string(root.join("src/lsp/mod.rs")).unwrap();
    for gone in [
        "pub(crate) popup:",
        "pub(crate) completion_request:",
        "pub(crate) completion_typing:",
        "pub(crate) signature:",
        "pub(crate) rename:",
        "pub(crate) snippet:",
        "pub(crate) hover_card:",
    ] {
        assert!(!host.contains(gone), "LspHost must not own interactive state: {gone}");
    }
    let events = std::fs::read_to_string(root.join("src/lsp/events.rs")).unwrap();
    assert!(events.contains("pending.owner"), "a reply is routed by the owning tab session");
    let client = std::fs::read_to_string(root.join("src/lsp/client.rs")).unwrap();
    assert!(client.contains("fn request_for("), "interactive requests must name their owner");
}

/// P0-12: the floating language windows are drawn by neutral view modules. The LSP UI layer
/// keeps orchestration only and must not grow its own drawing modules again.
#[test]
fn language_window_drawing_lives_in_the_neutral_view() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for moved in [
        "windows.rs",
        "windows_tests.rs",
        "signature.rs",
        "completion_columns.rs",
        "panel_layout.rs",
        "panel_text.rs",
        "panel_tests.rs",
    ] {
        assert!(
            !root.join("src/lsp/ui").join(moved).exists(),
            "{moved} moved back into src/lsp/ui"
        );
    }
    for neutral in [
        "lsp_windows.rs",
        "lsp_signature.rs",
        "lsp_completion_columns.rs",
        "lsp_panel.rs",
        "lsp_panel_text.rs",
        "lsp_panel_layout.rs",
    ] {
        assert!(
            root.join("src/view").join(neutral).is_file(),
            "{neutral} must live in crate::view"
        );
    }
    let ui = std::fs::read_to_string(root.join("src/lsp/ui.rs")).unwrap();
    for gone in ["mod windows;", "mod signature;", "mod completion_columns;"] {
        assert!(!ui.contains(gone), "src/lsp/ui.rs declares its own drawing module again: {gone}");
    }
    let windows = std::fs::read_to_string(root.join("src/view/lsp_windows.rs")).unwrap();
    assert!(!windows.contains("crate::App"), "the floating windows only draw data");
    let panel_view = std::fs::read_to_string(root.join("src/view/lsp_panel.rs")).unwrap();
    assert!(!panel_view.contains("crate::App"), "the language-services panel only draws data");
    let panel = std::fs::read_to_string(root.join("src/lsp/ui/panel.rs")).unwrap();
    assert!(
        !panel.contains("egui::Window::new"),
        "src/lsp/ui/panel.rs must not draw the panel window again"
    );
}

/// P0-11: key layers decide from one shared snapshot of the frame's input facts instead of
/// re-reading raw egui input. The window entry captures them; the language layer only consumes.
#[test]
fn language_input_layers_read_the_shared_input_facts() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let facts = std::fs::read_to_string(root.join("src/configure/input_facts.rs")).unwrap();
    assert!(facts.contains("pub(crate) struct InputFacts"), "InputFacts lives in configure");
    assert!(facts.contains("pub(crate) fn capture("), "InputFacts is captured once per frame");
    assert!(
        facts.contains("events: RefCell<Vec<Event>>")
            && facts.contains("pub(crate) fn retain(&self, keep: impl Fn(&Event) -> bool)"),
        "the retained snapshot follows every claim the facts apply to the context"
    );
    assert!(
        facts.contains("pub(crate) fn wants_keyboard(&self)"),
        "the shell's focus question is part of the shared facts"
    );
    for path in [
        "src/lsp/mod.rs",
        "src/lsp/ui.rs",
        "src/lsp/ui/keys.rs",
        "src/lsp/rename.rs",
        "src/lsp/rename_input.rs",
        "src/lsp/snippet_keys.rs",
        "src/app/ui/keyboard/keyboard.rs",
        "src/app/ui/keyboard/keymap.rs",
        "src/app/ui/keyboard/keys_find.rs",
        "src/app/ui/tabs/tab_keys.rs",
        "src/configure/markdown/inline/side_chords.rs",
        "src/configure/conf/chord.rs",
        "src/app/ui/editing/pending_card.rs",
        "src/app/ui/settings_controls/settings_shortcut.rs",
    ] {
        let source = std::fs::read_to_string(root.join(path)).unwrap();
        for banned in [".input(|", ".input_mut(|", "ctx.text_edit_focused("] {
            assert!(
                !source.contains(banned),
                "{path} reads raw egui input via `{banned}`; use InputFacts instead"
            );
        }
    }
    let keys = std::fs::read_to_string(root.join("src/lsp/ui/keys.rs")).unwrap();
    assert!(keys.contains("fn popup_action("), "the popup key decision stays in keys.rs");
    assert!(
        keys.contains("input: &InputFacts<'_>"),
        "the popup key decision reads the shared facts"
    );
    assert!(!keys.contains("fn swallow_keys"), "keys are swallowed through the facts, not ad hoc");
    let keyboard = std::fs::read_to_string(root.join("src/app/ui/keyboard/keyboard.rs")).unwrap();
    assert!(
        keyboard.contains("InputFacts::capture(ctx)"),
        "the window entry captures the frame facts"
    );
    assert!(
        keyboard.contains("crate::lsp::ui::handle_keys(self, ctx, &input)"),
        "the language layer consumes the same facts before the shell"
    );
    assert!(
        keyboard.contains("self.handle_keys(ctx, &input)"),
        "the shell's key layer consumes the same facts"
    );
    for call in [
        "self.suppress_overridden_defaults(input)",
        "self.apply_custom_keys(ctx, input)",
        "self.format_chords(ctx, input)",
        "self.tab_key(ctx, input)",
        "self.find_keys(ctx, input)",
        "self.folder_keys(input)",
    ] {
        assert!(
            keyboard.contains(call),
            "the document key table does not hand over the facts: {call}"
        );
    }
    let chord = std::fs::read_to_string(root.join("src/configure/conf/chord.rs")).unwrap();
    assert!(
        chord.contains(
            "pub(crate) fn pressed(&self, input: &crate::configure::input_facts::InputFacts<'_>)"
        ),
        "a binding matches against the shared facts, not egui's raw input"
    );
    for call in [
        "self.pending_keys(ctx, input)",
        "self.quick_take_typing(input)",
        "self.settings_keys(input)",
        "super::settings_controls::save_pressed(input)",
    ] {
        assert!(keyboard.contains(call), "a window key target does not take the facts: {call}");
    }
    // The palette overlay and the settings list draw from widget-level input; their key
    // entry points must still take the shared facts instead of reading egui themselves.
    let quick = std::fs::read_to_string(root.join("src/app/ui/launch/quick.rs")).unwrap();
    assert!(
        quick.contains("pub(crate) fn quick_take_typing(&mut self, input: &InputFacts<'_>)"),
        "the palette's key entry takes the shared facts"
    );
    let start = quick.find("pub(crate) fn quick_take_typing").unwrap();
    let body =
        &quick[start..start + quick[start..].find("pub(crate) fn quick_open_overlay").unwrap()];
    for banned in [".input(|", ".input_mut(|", "ctx.input"] {
        assert!(
            !body.contains(banned),
            "quick_take_typing reads raw egui input via `{banned}`; use InputFacts instead"
        );
    }
    assert!(
        body.contains("input.events()") && body.contains("input.retain("),
        "the palette reads and claims typing through the shared facts"
    );
    let controls =
        std::fs::read_to_string(root.join("src/app/ui/settings_controls/settings_controls.rs"))
            .unwrap();
    assert!(
        controls.contains("pub(super) fn save_pressed(input: &InputFacts<'_>) -> bool"),
        "the settings save chord reads the shared facts"
    );
    assert!(
        controls.contains("input.modifiers().command && input.pressed(egui::Key::S)"),
        "the settings save chord asks the facts, not egui"
    );
}
