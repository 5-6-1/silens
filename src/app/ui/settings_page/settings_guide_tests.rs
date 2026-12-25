use super::*;

#[test]
fn the_quick_start_links_ship_beside_the_program_and_other_pages_do_not() {
    for name in ["README.md", "README.zh-CN.md"] {
        let url = format!("https://github.com/5-6-1/silens/blob/main/{name}");
        let path = local_path(&url).expect("the repository carries its own README");
        assert_eq!(path.file_name().unwrap(), name);
        assert!(path.is_file());
    }
    assert!(local_path("https://github.com/5-6-1/silens/blob/main/docs/README.md").is_none());
    assert!(local_path("https://github.com/5-6-1/silens/issues").is_none());
}

#[test]
fn a_rename_or_fork_is_not_mistaken_for_the_shipped_guide() {
    assert!(local_path("https://example.com/5-6-1/silens/blob/main/README.md").is_none());
    assert!(local_path("https://github.com/5-6-1/silens/blob/dev/README.md").is_none());
}
