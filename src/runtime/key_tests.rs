//! The keyboard path, driven with synthetic events.
//!
//! Clicking the real window from a script was never reliable, and the bug this pins — Ctrl+Z
//! reaching the text widget instead of the document — is invisible to a shell test.

use crate::app::doc::Doc;

fn app_with_one_edited_tab() -> crate::App {
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::untitled());
    let state = crate::TabState {
        edit: crate::TabEdit {
            editor: Some(Doc::new("alpha\nbeta\n".to_owned())),
            saved: crate::Snapshot::of("alpha\nbeta\n", false),
            ..crate::TabEdit::default()
        },
        ..crate::TabState::default()
    };
    app.state.push(state);
    app.active = 0;
    // Edit through the model, as typing does.
    if let Some(doc) = app.state[0].edit.editor.as_mut() {
        doc.insert("Z");
    }
    app.note_edit_changed(0);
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

fn handle_keys(app: &mut crate::App, ctx: &egui::Context) {
    let input = crate::configure::input_facts::InputFacts::capture(ctx);
    app.handle_keys(ctx, &input);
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
    assert!(app.state[0].edit.dirty, "the insert marked the tab");
    let ctx = egui::Context::default();
    press(&ctx, egui::Key::Z, true, false);
    handle_keys(&mut app, &ctx);
    settle(&mut app);
    let text = app.state[0].edit.editor.as_ref().expect("model").text();
    assert_eq!(text, "alpha\nbeta\n", "the document itself went back");
    assert!(!app.state[0].edit.dirty, "and the mark followed it");
}

#[test]
fn ctrl_shift_z_puts_the_edit_back() {
    let mut app = app_with_one_edited_tab();
    let ctx = egui::Context::default();
    press(&ctx, egui::Key::Z, true, false);
    handle_keys(&mut app, &ctx);
    settle(&mut app);
    assert!(!app.state[0].edit.dirty);
    let ctx = egui::Context::default();
    press(&ctx, egui::Key::Z, true, true);
    handle_keys(&mut app, &ctx);
    assert_eq!(app.state[0].edit.editor.as_ref().expect("model").text(), "Zalpha\nbeta\n");
    assert!(app.state[0].edit.dirty, "a redo is a modification again");
}

#[test]
fn ctrl_z_walks_back_through_a_saved_file() {
    // A save clears the mark but not the history: hx undoes straight through a write, and a
    // Ctrl-Z that only worked while the tab was dirty looked like a history that stopped at the
    // last save (m17540).
    let mut app = app_with_one_edited_tab();
    app.state[0].edit.dirty = false;
    let ctx = egui::Context::default();
    press(&ctx, egui::Key::Z, true, false);
    handle_keys(&mut app, &ctx);
    settle(&mut app);
    let text = app.state[0].edit.editor.as_ref().expect("model").text();
    assert_eq!(text, "alpha\nbeta\n", "the save must not cut the history");
}

#[test]
fn a_key_the_reader_bound_runs_the_action_it_names() {
    // The binding is written the way the settings file writes it, then pressed for real: the
    // whole path from `settings.conf` to `Action` has to agree, not just the parser.
    // Folding is the action under test because it writes nothing: a test must not persist into
    // the reader's own settings file.
    let mut app = crate::App::new();
    app.settings.keys.clear();
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState {
        edit: crate::TabEdit {
            editor: Some(Doc::new("fn a() {\n    one();\n}\n".to_owned())),
            ..crate::TabEdit::default()
        },
        ..crate::TabState::default()
    });
    app.active = 0;
    assert!(app.settings.set("key.fold", "ctrl+shift+f").is_ok(), "the binding is a setting");
    assert!(app.state[0].view.folds.is_empty(), "nothing is folded to begin with");
    let ctx = egui::Context::default();
    press(&ctx, egui::Key::F, true, true);
    handle_keys(&mut app, &ctx);
    assert!(!app.state[0].view.folds.is_empty(), "the bound key folded the block at the caret");
}

#[test]
fn a_binding_that_names_no_action_is_refused() {
    let mut app = crate::App::new();
    app.settings.keys.clear();
    assert!(app.settings.set("key.nonsense", "ctrl+j").is_err());
    assert!(app.settings.set("key.save", "ctrl+").is_err(), "a chord needs a key");
    assert!(app.settings.get("key.nonsense").is_none(), "nothing half-written was kept");
    assert!(app.settings.get("key.save").is_none());
}

#[test]
fn an_extra_chord_in_a_written_list_runs_the_action() {
    let mut app = crate::App::new();
    app.settings.keys.clear();
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState {
        edit: crate::TabEdit {
            editor: Some(Doc::new("fn a() {\n    one();\n}\n".to_owned())),
            ..crate::TabEdit::default()
        },
        ..crate::TabState::default()
    });
    app.active = 0;
    assert!(app.settings.set("key.fold", "ctrl+shift+f, ctrl+alt+f").is_ok());
    assert!(app.settings.keys.contains_key("fold"));
    let ctx = egui::Context::default();
    press(&ctx, egui::Key::F, true, false);
    // `press` is Ctrl-only; add Alt for the second chord.
    ctx.input_mut(|input| input.modifiers.alt = true);
    handle_keys(&mut app, &ctx);
    assert!(!app.state[0].view.folds.is_empty(), "the second listed chord runs the action");
}
