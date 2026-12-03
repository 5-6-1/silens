//! Dropping files on the window opens them.

/// One dropped path, as the platform integration would hand it over.
#[derive(Debug)]
struct Drop(std::path::PathBuf);

impl egui::DroppedFile for Drop {
    fn path(&self) -> &std::path::Path {
        &self.0
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|error| error.to_string())
    }
}

/// A frame whose input carries a dropped file opens it, and one without drops changes nothing.
#[test]
fn a_dropped_file_opens() {
    let dir = std::env::temp_dir().join("just-open-dropped");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a folder");
    let file = dir.join("dropped.md");
    std::fs::write(&file, "# hi\n\nbody\n").expect("a file");
    let mut app = crate::App::new();
    let mut opened = false;
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        dropped_files: vec![std::sync::Arc::new(Drop(file.clone()))],
        ..Default::default()
    };
    let _ = crate::test_frame::run(&ctx, input, |ui| {
        opened = app.take_dropped_files(ui.ctx());
    });
    assert!(opened, "the drop was seen");
    assert_eq!(app.tabs.len(), 1);
    assert_eq!(app.tabs[0].name(), "dropped.md");
}

#[test]
fn a_frame_without_a_drop_does_nothing() {
    let mut app = crate::App::new();
    let mut opened = true;
    let ctx = egui::Context::default();
    let _ = crate::test_frame::run(&ctx, egui::RawInput::default(), |ui| {
        opened = app.take_dropped_files(ui.ctx());
    });
    assert!(!opened);
    assert!(app.tabs.is_empty());
}
