use super::layout::{diagnostics_height, limits};
use super::text::{failure_log, split_detail};
use crate::lsp::Status;

#[test]
fn server_stderr_is_only_surfaced_for_a_failure() {
    let log = vec!["WARN notify error: harmless watcher warning".to_owned()];
    for status in [Status::Starting, Status::Indexing, Status::Ready] {
        assert_eq!(failure_log(status, &log), None, "{status:?} hides stderr");
    }
    assert_eq!(failure_log(Status::Failed, &log), Some(log[0].as_str()));
}

#[test]
fn a_failure_shows_its_last_non_empty_log_line() {
    let log = vec!["first failure".to_owned(), "  ".to_owned(), "last failure".to_owned()];
    assert_eq!(failure_log(Status::Failed, &log), Some("last failure"));
    assert_eq!(failure_log(Status::Failed, &[]), None);
}

#[test]
fn a_long_path_wraps_without_splitting_its_label() {
    let (label, value) = split_detail("命令：C:\\tools\\rust-analyzer.exe").unwrap();
    assert_eq!(label, "命令：");
    assert_eq!(value, "C:\\tools\\rust-analyzer.exe");
}

#[test]
fn latin_labels_keep_their_spacing_before_the_colon() {
    let (label, value) = split_detail("Langage : rust").unwrap();
    assert_eq!(label, "Langage : ");
    assert_eq!(value, "rust");
}

#[test]
fn a_long_panel_never_reaches_past_the_window() {
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 1047.0));
    let (width, height) = limits(&screen);
    assert!(width <= 560.0);
    assert!(96.0 + height <= screen.height() - 16.0);
}

#[test]
fn a_narrow_window_shrinks_the_panel_with_its_margin() {
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(500.0, 720.0));
    let (width, height) = limits(&screen);
    assert_eq!(width, 452.0);
    assert_eq!(height, 608.0);
}

#[test]
fn a_long_list_leaves_room_for_the_panel_chrome() {
    let (_, height) =
        limits(&egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 1047.0)));
    assert_eq!(diagnostics_height(height), 295.0);
    assert_eq!(diagnostics_height(608.0), 120.0);
}
