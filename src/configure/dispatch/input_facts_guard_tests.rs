//! Guards that keep the shell and language key layers on the shared input facts.

/// P0-11: key layers decide from one shared snapshot of the frame's input facts instead of
/// re-reading raw egui input. The window entry captures them; the language layer only consumes.
#[test]
fn language_input_layers_read_the_shared_input_facts() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let facts = std::fs::read_to_string(root.join("src/configure/input_facts.rs")).unwrap();
    let claims = std::fs::read_to_string(root.join("src/configure/input_facts_claims.rs")).unwrap();
    assert!(facts.contains("pub(crate) struct InputFacts"), "InputFacts lives in configure");
    assert!(facts.contains("pub(crate) fn capture("), "InputFacts is captured once per frame");
    assert!(
        facts.contains("state: RefCell<InputSnapshot>")
            && facts.contains("pub(crate) fn from_snapshot(snapshot: InputSnapshot)")
            && claims
                .contains("pub(crate) fn retain(&self, mut keep: impl FnMut(&InputEvent) -> bool)"),
        "the retained snapshot follows every claim the facts apply to the context"
    );
    assert!(
        claims
            .contains("pub(crate) fn consume(&self, key: impl Into<crate::configure::input::Key>)")
            && claims.contains("pub(crate) fn swallow_editing(&self)"),
        "every event claim lives in the shared facts"
    );
    assert!(
        facts.contains("pub(crate) fn wants_keyboard(&self)"),
        "the shell's focus question is part of the shared facts"
    );
    for path in [
        "src/lsp/mod.rs",
        "src/app/ui/lsp.rs",
        "src/app/ui/lsp/keys.rs",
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
    let keys = std::fs::read_to_string(root.join("src/app/ui/lsp/keys.rs")).unwrap();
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
        keyboard.contains("crate::app::ui::lsp::handle_keys(self, ctx, &input)"),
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

/// P0-11: outside the shared facts and the two event-injection seams, no production file asks
/// egui for raw input. The only exceptions are OS viewport facts and dropped files, which are
/// platform state rather than the frame's gestures.
#[test]
fn raw_input_is_read_only_in_the_shared_facts_and_platform_layers() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut sources = Vec::new();
    for dir in ["src/app", "src/configure", "src/lsp"] {
        collect_rust(&root.join(dir), &mut sources);
    }
    assert!(sources.len() > 100, "the scan reads the real source tree");
    let mut scanned = 0;
    for path in sources {
        let relative = path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        if name.ends_with("_tests.rs") || name == "tests.rs" || relative.contains("/tests/") {
            continue;
        }
        if relative == "src/configure/input_facts.rs"
            || relative == "src/configure/input_facts_claims.rs"
            || relative == "src/configure/input_facts_backend.rs"
            || relative == "src/app/control/protocol/control_keys.rs"
            || relative == "src/app/ui/egui_shell.rs"
        {
            continue;
        }
        scanned += 1;
        let source = std::fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = source.lines().collect();
        for (index, line) in lines.iter().enumerate() {
            if !line.contains(".input(|") && !line.contains(".input_mut(|") {
                continue;
            }
            let window = lines[index..(index + 4).min(lines.len())].join("\n");
            let platform = window.contains("viewport()")
                || window.contains("raw.hovered_files")
                || window.contains("raw.dropped_files");
            assert!(
                platform,
                "{relative}:{} reads raw egui input; use InputFacts instead",
                index + 1
            );
        }
        assert!(
            !source.contains("ctx.text_edit_focused("),
            "{relative} reads egui focus directly; use InputFacts instead"
        );
    }
    assert!(scanned > 50, "the scan checked production files, not just tests");
}

fn collect_rust(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            collect_rust(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}
