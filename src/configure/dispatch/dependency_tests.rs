//! Guards on the configuration layer's remaining dependency on the shell.

/// Keep the remaining reverse dependencies from growing and forbid the old shell hooks from
/// reappearing while the larger domain moves are in progress.
#[test]
fn configuration_layer_reverse_dependencies_do_not_grow() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    collect(&root.join("src/configure"), &mut files);
    files.sort();
    assert!(
        files.len() <= 14,
        "a new configure file started depending on crate::app (baseline 14): {files:?}"
    );
    let mut forbidden = Vec::new();
    for file in &files {
        let Ok(text) = std::fs::read_to_string(file) else {
            continue;
        };
        for hook in ["plain_session_handle(", "render_as_mut("] {
            if text.contains(hook) {
                forbidden.push(format!("{}: {hook}", file.display()));
            }
        }
    }
    assert!(forbidden.is_empty(), "removed shell hooks returned: {forbidden:?}");

    fn collect(dir: &std::path::Path, files: &mut Vec<std::path::PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                collect(&path, files);
                continue;
            }
            if path.extension().and_then(|e| e.to_str()) != Some("rs")
                || path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.ends_with("_tests.rs"))
            {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            let production = text.split("#[cfg(test)]").next().unwrap_or("");
            if production.contains("crate::app") {
                files.push(path);
            }
        }
    }
}
