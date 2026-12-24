use super::{Directory, OutlineDrag, TOP_SLACK};
use egui::{Rect, pos2, vec2};

/// The layout reports a heading's place on the screen; when scrolled by `offset` that place moves.
fn marks(tops: [f32; 3], offset: f32, viewport_top: f32) -> Vec<(usize, Rect)> {
    tops.iter()
        .enumerate()
        .map(|(index, top)| {
            let shown = top - offset + viewport_top;
            (index, Rect::from_min_size(pos2(0.0, shown), vec2(100.0, 30.0)))
        })
        .collect()
}

#[test]
fn the_highlight_follows_the_last_heading_the_reader_passed() {
    let tops = [100.0, 500.0, 900.0];
    let viewport = Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 700.0));
    let mut directory = Directory::default();

    directory.observe(&marks(tops, 0.0, 0.0), 0.0, viewport);
    assert_eq!(directory.active, Some(0));
    directory.observe(&marks(tops, 250.0, 0.0), 250.0, viewport);
    assert_eq!(directory.active, Some(0));
    directory.observe(
        &marks(tops, 500.0 - TOP_SLACK + 1.0, 0.0),
        500.0 - TOP_SLACK + 1.0,
        viewport,
    );
    assert_eq!(directory.active, Some(1));
    directory.observe(&marks(tops, 900.0, 0.0), 900.0, viewport);
    assert_eq!(directory.active, Some(2));
}

#[test]
fn a_section_follows_the_scroll_offset_not_the_screen_height() {
    let tops = [20.0, 420.0, 820.0];
    let viewport = Rect::from_min_size(pos2(0.0, 200.0), vec2(800.0, 700.0));
    let mut directory = Directory::default();

    directory.observe(&marks(tops, 100.0, 200.0), 100.0, viewport);
    assert_eq!(directory.active, Some(0));
    directory.observe(&marks(tops, 420.0, 200.0), 420.0, viewport);
    assert_eq!(directory.active, Some(1));
}

#[test]
fn a_jump_is_taken_once_and_clears_when_the_reader_takes_over() {
    let mut directory = Directory::default();
    assert_eq!(directory.take_jump(), None);
    directory.jump = Some(2);
    assert_eq!(directory.take_jump(), Some(2));
    assert_eq!(directory.take_jump(), None);
}

#[test]
fn the_outline_remembers_only_its_usable_width_and_reopens() {
    let root = std::env::temp_dir().join(format!("silens-outline-width-{}", std::process::id()));
    std::fs::create_dir_all(&root).expect("test directory");
    let settings = root.join("settings.conf");
    let saved = root.join("view.conf.outline");
    crate::settings::with_test_path(settings, || {
        let mut directory = Directory::default();
        directory.load();
        assert!(directory.is_open());
        assert_eq!(directory.outline_width(1000.0), Some(240.0));

        directory.apply_drag(Some(OutlineDrag::Width(180.0)), 240.0, false);
        directory.apply_drag(None, 180.0, true);
        let resized = std::fs::read_to_string(&saved).expect("resized width is saved");
        assert!(resized.contains("width = 180.0"));
        assert!(!resized.contains("open ="));

        // The close gesture shrinks below CLOSE_AT first; it must not replace the usable width.
        directory.apply_drag(Some(OutlineDrag::Close), 100.0, true);
        assert!(!directory.is_open());
        assert_eq!(directory.outline_width(1000.0), None);
        let closed = std::fs::read_to_string(&saved).expect("closed shape is saved");
        assert!(!closed.contains("open = false"));
        directory.reopen();
        assert!(directory.is_open());
        assert_eq!(directory.outline_width(1000.0), Some(180.0));

        directory.toggle();
        assert!(!directory.is_open());
        let mut reopened = Directory::default();
        reopened.load();
        assert!(reopened.is_open(), "hiding is session-only");
        assert_eq!(reopened.outline_width(1000.0), Some(180.0));
    });
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn a_legacy_closed_sidecar_comes_back_at_the_default_width() {
    let root = std::env::temp_dir().join(format!("silens-outline-legacy-{}", std::process::id()));
    std::fs::create_dir_all(&root).expect("test directory");
    let settings = root.join("settings.conf");
    let saved = root.join("view.conf.outline");
    std::fs::write(&saved, "# silens settings outline v1\nopen = false\nwidth = 75.9\n").unwrap();
    crate::settings::with_test_path(settings, || {
        let mut directory = Directory::default();
        directory.load();
        assert!(directory.is_open());
        assert_eq!(directory.outline_width(1000.0), Some(240.0));
    });
    let _ = std::fs::remove_dir_all(root);
}
