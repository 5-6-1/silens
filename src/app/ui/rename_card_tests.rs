//! The rename card: it is visible, it owns the keyboard, and Enter commits.

use egui::{Event, Key, Modifiers};

fn frame(events: Vec<Event>, mut step: impl FnMut(&egui::Context)) {
    let ctx = egui::Context::default();
    let input = egui::RawInput { events, ..Default::default() };
    let _ = crate::test_frame::run(&ctx, input, |ui| step(ui.ctx()));
}

fn key(key: Key) -> Event {
    Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }
}

/// While the card is up, every key is taken: renaming used to type into the document as well.
#[test]
fn renaming_takes_the_keys() {
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState {
        edit: crate::TabEdit {
            editor: Some(crate::app::doc::Doc::new("text".to_owned())),
            ..crate::TabEdit::default()
        },
        ..crate::TabState::default()
    });
    app.active = 0;
    app.renaming = Some((0, "text".to_owned()));
    let mut left = 0;
    frame(vec![Event::Text("x".to_owned()), key(Key::Enter)], |ctx| {
        assert!(app.rename_keys(ctx), "the card takes the keyboard");
        left = ctx.input(|input| {
            input.events.iter().filter(|event| !matches!(event, Event::WindowFocused(_))).count()
        });
    });
    assert_eq!(left, 0, "nothing is left for the body: {left}");
    assert_eq!(app.rename_go, Some(true), "Enter says commit");
}

/// Esc says cancel, and the document is untouched either way.
#[test]
fn escape_cancels_a_rename() {
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState::default());
    app.active = 0;
    app.renaming = Some((0, "old".to_owned()));
    frame(vec![key(Key::Escape)], |ctx| {
        app.rename_keys(ctx);
    });
    assert_eq!(app.rename_go, Some(false), "Esc says cancel");
    assert!(app.renaming.is_some(), "the card waits for its answer to be applied");
}

/// Without a card the keys are left exactly as they are.
#[test]
fn no_card_means_no_interference() {
    let mut app = crate::App::new();
    let mut left = 0;
    frame(vec![Event::Text("x".to_owned())], |ctx| {
        assert!(!app.rename_keys(ctx));
        left = ctx.input(|input| input.events.len());
    });
    assert_eq!(left, 1, "the text stays for the document");
}

/// The card applies the letters itself: a rename field whose focus the drawn page steals between
/// frames used to swallow everything, and Enter committed the old name unchanged.
#[test]
fn the_card_applies_what_is_typed() {
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState::default());
    app.active = 0;
    app.renaming = Some((0, "old".to_owned()));
    app.rename_fresh = true;
    frame(vec![Event::Text("n".to_owned())], |ctx| {
        app.rename_keys(ctx);
    });
    assert_eq!(app.renaming.as_ref().map(|(_, name)| name.as_str()), Some("n"));
    frame(vec![Event::Text("ew".to_owned())], |ctx| {
        app.rename_keys(ctx);
    });
    assert_eq!(app.renaming.as_ref().map(|(_, name)| name.as_str()), Some("new"));
}

/// Backspace takes one letter back, the same way a field would.
#[test]
fn backspace_takes_a_letter_back() {
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState::default());
    app.active = 0;
    app.renaming = Some((0, "ab".to_owned()));
    app.rename_fresh = false;
    frame(vec![key(Key::Backspace)], |ctx| {
        app.rename_keys(ctx);
    });
    assert_eq!(app.renaming.as_ref().map(|(_, name)| name.as_str()), Some("a"));
}

/// A whole frame: the card opens, Enter is pressed, the tab is renamed.
#[test]
fn enter_commits_the_name() {
    let dir = std::env::temp_dir().join("just-open-rename-frame");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a folder");
    let file = dir.join("old.txt");
    std::fs::write(&file, "word\n").expect("a file");
    let mut app = crate::App::new();
    app.open(file.clone());
    app.active = 0;
    app.renaming = Some((0, "renamed.txt".to_owned()));
    let ctx = egui::Context::default();
    let input = egui::RawInput { events: vec![key(Key::Enter)], ..Default::default() };
    let _ = crate::test_frame::run(&ctx, input, |ui| {
        let ctx = ui.ctx();
        app.handle_keys(ctx);
        assert_eq!(app.rename_go, Some(true), "enter asked to commit");
        app.rename_card(ctx);
    });
    assert!(app.renaming.is_none(), "the card closed");
    assert_eq!(app.tabs[0].name(), "renamed.txt", "the name was taken");
    assert!(dir.join("renamed.txt").exists(), "the file on disk moved too");
}

/// The card's field takes the focus, so what is typed lands in it.
#[test]
fn the_field_takes_the_focus_and_the_letters() {
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState::default());
    app.active = 0;
    app.renaming = Some((0, "old".to_owned()));
    let ctx = egui::Context::default();
    for _ in 0..3 {
        let input = egui::RawInput::default();
        let _ = crate::test_frame::run(&ctx, input, |ui| {
            let ctx = ui.ctx();
            app.handle_keys(ctx);
            app.rename_card(ctx);
        });
        eprintln!("focused = {:?}", ctx.memory(|m| m.focused()));
    }
    let input = egui::RawInput { events: vec![Event::Text("n".to_owned())], ..Default::default() };
    let _ = crate::test_frame::run(&ctx, input, |ui| {
        let ctx = ui.ctx();
        app.handle_keys(ctx);
        app.rename_card(ctx);
    });
    assert_eq!(app.renaming.as_ref().map(|(_, name)| name.as_str()), Some("oldn"));
}

/// The extension rides along: typing a bare stem keeps the tab a Markdown note.
#[test]
fn the_extension_stays_unless_a_new_one_is_typed() {
    let dir = std::env::temp_dir().join("just-open-rename-ext");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a folder");
    let file = dir.join("note.md");
    std::fs::write(&file, "word\n").expect("a file");
    let mut app = crate::App::new();
    app.open(file);
    app.active = 0;
    app.begin_rename(0);
    assert_eq!(app.renaming.as_ref().map(|(_, name)| name.as_str()), Some("note"));
    frame(vec![Event::Text("other".to_owned())], |ctx| {
        app.rename_keys(ctx);
    });
    frame(vec![key(Key::Enter)], |ctx| {
        app.handle_keys(ctx);
        app.rename_card(ctx);
    });
    assert!(dir.join("other.md").exists(), "the note kept its suffix");
}
