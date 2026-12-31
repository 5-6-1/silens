//! Guards that keep the configuration layer independent of the shell.

/// No configuration file may reach into the shell. A new file must not join this list.
const ALLOWED_REVERSE_DEPENDENCIES: &[&str] = &[];

/// Keep the remaining reverse dependencies from growing and forbid the old shell hooks from
/// reappearing while the larger domain moves are in progress.
#[test]
fn configuration_layer_reverse_dependencies_do_not_grow() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    collect(&root.join("src/configure"), &mut files);
    files.sort();
    assert!(files.is_empty(), "configure files started depending on crate::app again: {files:?}");
    let mut unexpected = Vec::new();
    for file in &files {
        let relative = file.strip_prefix(root).unwrap_or(file).to_string_lossy().replace('\\', "/");
        if !ALLOWED_REVERSE_DEPENDENCIES.contains(&relative.as_str()) {
            unexpected.push(relative);
        }
    }
    assert!(
        unexpected.is_empty(),
        "configure files outside the reverse-dependency allowlist: {unexpected:?}"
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

/// P0-8 burn-down baseline: no production file outside this list may refer to `SharedSession`.
/// The list may only shrink as sessions move into their owning configuration instances.
const SESSION_HANDLE_HOLDERS: &[&str] = &[
    "src/app/edit/storage/tab_state.rs",
    "src/app/view/render/instance.rs",
    "src/configure/dispatch/traits.rs",
    "src/configure/markdown/document/configure.rs",
    "src/configure/markdown/mod.rs",
    "src/configure/plain/render.rs",
    "src/configure/plain/session.rs",
    "src/configure/rendering/text.rs",
];

#[test]
fn session_handle_holders_do_not_grow() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    collect_sources(&root.join("src"), &mut files);
    let mut holders = Vec::new();
    for path in files {
        let relative =
            path.strip_prefix(root).unwrap_or(&path).to_string_lossy().replace('\\', "/");
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        // Scan the whole file: `#[cfg(test)]` also marks individual test-only items
        // (imports, methods) rather than only a trailing test module.
        if text.contains("SharedSession") {
            holders.push(relative);
        }
    }
    holders.sort();
    let mut expected = SESSION_HANDLE_HOLDERS.to_vec();
    expected.sort_unstable();
    assert_eq!(
        holders, expected,
        "SharedSession must not spread; only the P0-8 burn-down allowlist may hold it"
    );
}

fn collect_sources(dir: &std::path::Path, files: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().and_then(|n| n.to_str()) != Some("tests") {
                collect_sources(&path, files);
            }
            continue;
        }
        let is_test =
            path.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.ends_with("_tests.rs"));
        if path.extension().and_then(|e| e.to_str()) == Some("rs") && !is_test {
            files.push(path);
        }
    }
}
