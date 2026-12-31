//! Walking into an archive: the listing opens members, and a member is read-only for a reason.
//!
//! A member lives inside a zip the reader never opened as a file (`Source::Indirect`), so it can
//! be read and drawn but never written back — `active_text` refuses it and `save` says why.

use std::io::Write;

fn zip_with(path: &std::path::Path, members: &[(&str, &str)]) {
    let file = std::fs::File::create(path).expect("a place to write the fixture");
    let mut writer = zip::ZipWriter::new(file);
    let options: zip::write::SimpleFileOptions = zip::write::SimpleFileOptions::default();
    for (name, body) in members {
        writer.start_file(*name, options).expect("a member");
        writer.write_all(body.as_bytes()).expect("its bytes");
    }
    writer.finish().expect("a finished archive");
}

fn app_with_zip(name: &str, members: &[(&str, &str)]) -> crate::App {
    let dir = std::env::temp_dir().join(format!("jo-member-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a fixture folder");
    let path = dir.join("pack.zip");
    zip_with(&path, members);
    let mut doc = crate::Document::new(&path).expect("a zip document");
    doc.load_container().expect("the member list");
    let mut app = crate::App::new();
    app.tabs.push(doc);
    app.state.push(crate::TabState::default());
    app.active = 0;
    app
}

#[test]
fn a_member_opens_in_its_own_read_only_tab() {
    let mut app = app_with_zip("open", &[("notes.txt", "第一行\n第二行\n"), ("data.csv", "a,b\n")]);
    // The listing is sorted by name: data.csv first, notes.txt second.
    app.state[0].view.cursor = 1;
    app.open_selected();
    assert_eq!(app.tabs.len(), 2, "the member did not open: {}", app.tabs.len());
    assert_eq!(app.tabs[1].name(), "notes.txt");
    assert!(
        matches!(app.tabs[1].source(), crate::Source::Indirect(..)),
        "a member must stay a member, not become a path of its own"
    );
    assert_eq!(
        app.state[1].file.forced_read_only,
        crate::ForcedReadOnly::Member,
        "a member is not the reader's to write"
    );
    let crate::Data::Text(window) = app.tabs[1].data() else {
        panic!("a .txt member should be text");
    };
    assert!(
        window.text.contains("第一行"),
        "the member's own bytes were not read: {:?}",
        window.text
    );
}

#[test]
fn a_member_has_no_text_to_save() {
    let mut app = app_with_zip("save", &[("notes.txt", "body\n")]);
    app.state[0].view.cursor = 0;
    app.open_selected();
    assert!(
        app.active_text().is_none(),
        "active_text handed out a path for a member; save would rewrite the archive"
    );
}

#[test]
fn enter_opens_the_selected_archive_member() {
    let mut app = app_with_zip("enter", &[("notes.txt", "第一行\n"), ("data.csv", "a,b\n")]);
    // The listing is sorted by name: data.csv first, notes.txt second.
    app.state[0].view.cursor = 1;
    let ctx = egui::Context::default();
    let enter = egui::Event::Key {
        key: egui::Key::Enter,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    let input = egui::RawInput { events: vec![enter], ..Default::default() };
    let _ = crate::test_frame::run(&ctx, input, |ui| {
        app.folder_keys(&crate::configure::input_facts::InputFacts::capture(ui.ctx()));
    });
    assert_eq!(app.tabs.len(), 2, "Enter must walk into the selected member");
    assert_eq!(app.tabs[1].name(), "notes.txt");
}

#[test]
fn a_member_that_is_an_archive_lists_its_own() {
    // Build an inner zip, then wrap it in an outer one: one member, itself a container.
    let dir = std::env::temp_dir().join(format!("jo-member-{}-nested", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a fixture folder");
    let inner = dir.join("inner.zip");
    zip_with(&inner, &[("deep.txt", "deep\n")]);
    let bytes = std::fs::read(&inner).expect("the inner archive");
    let outer = dir.join("pack.zip");
    {
        let file = std::fs::File::create(&outer).expect("a place to write the fixture");
        let mut writer = zip::ZipWriter::new(file);
        let options: zip::write::SimpleFileOptions = zip::write::SimpleFileOptions::default();
        writer.start_file("inner.zip", options).expect("the member");
        writer.write_all(&bytes).expect("its bytes");
        writer.finish().expect("a finished archive");
    }
    let mut doc = crate::Document::new(&outer).expect("an outer zip document");
    doc.load_container().expect("the outer member list");
    let mut app = crate::App::new();
    app.tabs.push(doc);
    app.state.push(crate::TabState::default());
    app.active = 0;
    app.open_selected();
    assert_eq!(app.tabs.len(), 2);
    let crate::Data::Container(container) = app.tabs[1].data() else {
        panic!("a zip member should open as an archive");
    };
    assert_eq!(container.members.len(), 1, "the inner archive's own listing");
    assert_eq!(container.members[0].name, "deep.txt");
}
