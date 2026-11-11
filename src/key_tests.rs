//! The keyboard path, driven with synthetic events.
//!
//! Clicking the real window from a script was never reliable, and the bug this pins — Ctrl+Z
//! reaching the text widget instead of the document — is invisible to a shell test.

use crate::app::doc::Doc;

fn app_with_one_edited_tab() -> crate::App {
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::untitled());
    let state = crate::TabState {
        editor: Some(Doc::new("alpha\nbeta\n".to_owned())),
        saved: crate::Snapshot::of("alpha\nbeta\n", false),
        ..crate::TabState::default()
    };
    app.state.push(state);
    app.active = 0;
    // Edit through the model, as typing does.
    if let Some(doc) = app.state[0].editor.as_mut() {
        doc.insert("Z");
    }
    app.recompute_dirty(0);
    app
}

fn press(ctx: &egui::Context, key: egui::Key, command: bool, shift: bool) {
    ctx.input_mut(|input| {
        input.modifiers.command = command;
        input.modifiers.shift = shift;
        input.events.push(egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: input.modifiers,
        });
    });
}

/// Let the hash worker settle the modified mark, as a frame would.
fn settle(app: &mut crate::App) {
    for _ in 0..200 {
        if !app.poll_hash_jobs() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
}

#[test]
fn ctrl_z_undoes_the_document_and_clears_the_mark() {
    let mut app = app_with_one_edited_tab();
    assert!(app.state[0].dirty, "the insert marked the tab");
    let ctx = egui::Context::default();
    press(&ctx, egui::Key::Z, true, false);
    app.handle_keys(&ctx);
    settle(&mut app);
    let text = app.state[0].editor.as_ref().expect("model").text();
    assert_eq!(text, "alpha\nbeta\n", "the document itself went back");
    assert!(!app.state[0].dirty, "and the mark followed it");
}

#[test]
fn ctrl_shift_z_puts_the_edit_back() {
    let mut app = app_with_one_edited_tab();
    let ctx = egui::Context::default();
    press(&ctx, egui::Key::Z, true, false);
    app.handle_keys(&ctx);
    settle(&mut app);
    assert!(!app.state[0].dirty);
    let ctx = egui::Context::default();
    press(&ctx, egui::Key::Z, true, true);
    app.handle_keys(&ctx);
    assert_eq!(app.state[0].editor.as_ref().expect("model").text(), "Zalpha\nbeta\n");
    assert!(app.state[0].dirty, "a redo is a modification again");
}
