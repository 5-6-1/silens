use super::*;

#[test]
fn rank_finds_a_subsequence() {
    let path = std::path::PathBuf::from(r"D:\spike\kitchen-sink.md");
    assert!(quick_rank::rank("kitchen", &path).is_some(), "kitchen should match");
    assert!(quick_rank::rank("ks", &path).is_some(), "initials should match");
    assert!(quick_rank::rank("zzz", &path).is_none(), "zzz should not match");
}

/// The list is read again each time the palette opens: a file written while the editor was
/// running has to be findable without a restart.
#[test]
fn the_candidates_are_read_again_on_every_open() {
    let dir = std::env::temp_dir().join("jo-quick-refresh");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a folder");
    let first = dir.join("first.txt");
    std::fs::write(&first, b"a").expect("the first file");
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::open(&first).expect("a document"));
    app.state.push(crate::TabState::default());
    app.active = 0;
    // The palette remembers a list from before; the folder has a new file in it.
    app.quick = Some(QuickOpen { all: vec![first.clone()], focus: true, ..QuickOpen::default() });
    let later = dir.join("later.txt");
    std::fs::write(&later, b"b").expect("the later file");
    let ctx = egui::Context::default();
    let _ = crate::test_frame::run(&ctx, egui::RawInput::default(), |ui| {
        app.quick_open_overlay(ui.ctx())
    });
    let all = app.quick.as_ref().expect("the palette is still up").all.clone();
    assert!(all.contains(&later), "the new file is a candidate: {all:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Typing in the same breath as pressing the chord must reach the query, not the document.
#[test]
fn the_first_keystrokes_land_in_the_query() {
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
    app.quick = Some(QuickOpen { focus: true, ..QuickOpen::default() });
    let ctx = egui::Context::default();
    let input =
        egui::RawInput { events: vec![egui::Event::Text("ab".to_owned())], ..Default::default() };
    let _ = crate::test_frame::run(&ctx, input, |ui| {
        let facts = crate::configure::input_facts::InputFacts::capture(ui.ctx());
        app.handle_keys(ui.ctx(), &facts);
    });
    assert_eq!(app.quick.as_ref().expect("still open").query, "ab", "the query takes them");
    assert_eq!(
        app.state[0].edit.editor.as_ref().expect("an editor").text().as_ref(),
        "text",
        "and the document does not"
    );
}

/// A plain query matches names, not the folders above them: 「rs」 used to list every file
/// under `C:\Users` because the path itself contained the letters.
#[test]
fn the_folder_beside_a_name_is_short() {
    assert_eq!(tail_of(r"C:\Users\someone\notes"), r"someone\notes");
    assert_eq!(tail_of("/home/someone/notes"), r"someone\notes");
    assert_eq!(tail_of(r"D:\spike"), r"D:\spike", "a drive root is part of the folder's name");
    assert_eq!(tail_of(""), "");
}

#[test]
fn a_plain_query_does_not_match_the_directory() {
    let path = std::path::PathBuf::from(r"C:\Users\someone\notes.md");
    assert!(quick_rank::rank("rs", &path).is_none(), "the name holds no r or s: {path:?}");
    assert!(quick_rank::rank("notes", &path).is_some(), "the name still matches");
}

/// Typing or pasting a whole path is a request to open that file, not a search.
#[test]
fn a_typed_path_opens_on_enter() {
    let dir = std::env::temp_dir().join("jo-quick-typed-path");
    let _ = std::fs::create_dir_all(&dir);
    let target = dir.join("only-here.txt");
    std::fs::write(&target, b"x").expect("the file");
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::untitled());
    app.state.push(crate::TabState::default());
    app.active = 0;
    app.quick = Some(QuickOpen {
        query: target.display().to_string(),
        focus: true,
        ..QuickOpen::default()
    });
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        events: vec![egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::default(),
        }],
        ..Default::default()
    };
    let _ = crate::test_frame::run(&ctx, input, |ui| app.quick_open_overlay(ui.ctx()));
    assert!(app.quick.is_none(), "the palette closed");
    let opened = app.tabs.last().expect("a tab");
    assert_eq!(opened.source().display(), target.display().to_string());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn ranks_a_real_folder() {
    let dir = std::env::temp_dir().join("silens-quick-test");
    let _ = std::fs::create_dir_all(&dir);
    let plain = dir.join("alpha.txt");
    let task = dir.join("one-task.md");
    let _ = std::fs::write(&plain, b"a");
    let _ = std::fs::write(&task, b"t");
    let files = [plain, task];
    let hits: Vec<_> =
        files.iter().filter(|path| quick_rank::rank("task", path).is_some()).collect();
    assert_eq!(hits.len(), 1, "only the task file should match");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Typing a filename narrows the painted candidates; Enter opens the one that remains.
#[test]
fn a_query_filters_the_palette_and_enter_opens_the_match() {
    let dir = std::env::temp_dir().join("silens-quick-filter");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a folder");
    let alpha = dir.join("alpha.txt");
    let beta = dir.join("beta.txt");
    std::fs::write(&alpha, b"a").expect("alpha fixture");
    std::fs::write(&beta, b"b").expect("beta fixture");
    let mut app = crate::App::new();
    app.tabs.push(crate::Document::open(&alpha).expect("the open alpha tab"));
    app.state.push(crate::TabState::default());
    app.active = 0;
    app.quick =
        Some(QuickOpen { all: vec![alpha, beta.clone()], focus: true, ..QuickOpen::default() });
    let ctx = egui::Context::default();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1000.0, 700.0));
    let typing = egui::RawInput {
        screen_rect: Some(screen),
        events: vec![egui::Event::Text("beta".to_owned())],
        ..Default::default()
    };
    let _ = crate::test_frame::run(&ctx, typing, |ui| {
        let facts = crate::configure::input_facts::InputFacts::capture(ui.ctx());
        app.handle_keys(ui.ctx(), &facts);
        app.quick_open_overlay(ui.ctx());
    });
    assert_eq!(app.quick.as_ref().expect("still open").query, "beta");
    // The field has taken the query; the candidate list now stays as it was ranked.
    app.quick.as_mut().expect("still open").focus = false;
    let enter = egui::RawInput {
        screen_rect: Some(screen),
        events: vec![egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
        ..Default::default()
    };
    let _ = crate::test_frame::run(&ctx, enter, |ui| {
        let facts = crate::configure::input_facts::InputFacts::capture(ui.ctx());
        app.handle_keys(ui.ctx(), &facts);
        app.quick_open_overlay(ui.ctx());
    });
    assert!(app.quick.is_none(), "the palette closes on Enter");
    let opened = app.tabs.last().expect("an opened tab");
    assert_eq!(
        opened.source().display(),
        beta.display().to_string(),
        "the filename query must leave beta.txt as the only candidate"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
