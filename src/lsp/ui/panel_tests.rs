use super::{Status, failure_log, text::split_detail};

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
