//! Local copies of the documents linked from a settings note.
//!
//! A release ships its README beside the executable. A reader who follows 快速上手 should get
//! that page in a tab even without a network connection; documentation pages without a local
//! copy keep opening in the browser.

use std::path::{Path, PathBuf};

/// Where a link click leaves the chosen local document for the settings page to open.
pub(crate) fn pending_id() -> egui::Id {
    egui::Id::unique("settings-local-document")
}

/// The documentation file whose web link is `url`, if a local copy can be found.
pub(crate) fn local_path(url: &str) -> Option<PathBuf> {
    const ROOT: &str = "https://github.com/5-6-1/silens/blob/main/";
    let name = url.strip_prefix(ROOT)?;
    if !matches!(name, "README.md" | "README.zh-CN.md") {
        return None;
    }
    let beside_exe = std::env::current_exe().ok()?.parent()?.join(name);
    candidates(
        beside_exe,
        std::env::current_dir().ok(),
        Some(PathBuf::from(env!("CARGO_MANIFEST_DIR"))),
    )
    .into_iter()
    .find(|path| path.is_file())
}

fn candidates(beside_exe: PathBuf, cwd: Option<PathBuf>, source: Option<PathBuf>) -> Vec<PathBuf> {
    let name = beside_exe.file_name().map(|name| Path::new(name).to_path_buf());
    let mut found = vec![beside_exe];
    for root in [cwd, source].into_iter().flatten() {
        if let Some(name) = &name {
            found.push(root.join(name));
        }
    }
    found
}

#[cfg(test)]
#[path = "settings_guide_tests.rs"]
mod tests;
