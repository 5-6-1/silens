//! Guards that keep the shell and language key layers on the shared input facts.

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
