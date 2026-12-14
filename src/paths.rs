//! Where the program keeps the files that belong to it.
//!
//! The directory carries the program's name, and the name changed once (`just-open` → `silens`).
//! A reader who upgrades in place must not lose their settings, placements or window size, so the
//! first run copies the old directory across, once, and every write after that goes to the new
//! name. The old name appears in this file and nowhere else.

use std::path::{Path, PathBuf};

/// The directory this program's own files live in, under the profile directory.
pub const DIR: &str = "silens";

/// The name the directory carried before the rename. Read once, then never again.
const OLD: &str = "just-open";

/// The profile directory: `%APPDATA%`, or `~/.config` where that variable is missing.
pub fn profile() -> Option<PathBuf> {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
}

/// The cache directory: `%LOCALAPPDATA%`, or `~/.cache` where that variable is missing.
pub fn cache() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")))
}

/// `base/DIR`. Pure: naming a path never touches the disk, so a caller that only wants to know
/// where a file *would* live (a test, a `--cmd` client that finds nothing) cannot copy anything.
pub fn under(base: &Path) -> PathBuf {
    base.join(DIR)
}

/// Carry the old name's files into the new directory, once, for both the profile and the cache.
///
/// Called from `main` before anything reads a path. Nothing is deleted: the old directory stays
/// as it was, so a reader who goes back to an older build still finds their files.
pub fn migrate() {
    for base in [profile(), cache()].into_iter().flatten() {
        adopt(&base);
    }
}

/// The copy itself: only when the new directory is absent, and only ever one way.
fn adopt(base: &Path) {
    let new = base.join(DIR);
    let old = base.join(OLD);
    if !new.exists() && old.is_dir() {
        let _ = copy_tree(&old, &new);
    }
}

/// Copy every file below `from` into `to`, making directories as they come.
fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)?.filter_map(Result::ok) {
        let source = entry.path();
        let target = to.join(entry.file_name());
        if source.is_dir() {
            copy_tree(&source, &target)?;
        } else {
            std::fs::copy(&source, &target)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_new_directory_is_copied_from_the_old_one_and_the_old_one_kept() {
        let root = std::env::temp_dir().join(format!("silens-paths-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join(OLD).join("recovery")).unwrap();
        std::fs::write(root.join(OLD).join("settings.conf"), "wrap=false").unwrap();
        std::fs::write(root.join(OLD).join("recovery").join("1.txt"), "page").unwrap();

        // Naming the path is not an action: nothing exists until `migrate` runs.
        assert_eq!(under(&root), root.join(DIR));
        assert!(!root.join(DIR).exists());

        adopt(&root);
        let dir = under(&root);
        assert_eq!(std::fs::read_to_string(dir.join("settings.conf")).unwrap(), "wrap=false");
        assert_eq!(std::fs::read_to_string(dir.join("recovery").join("1.txt")).unwrap(), "page");

        // A second run must not overwrite what the new directory already holds.
        std::fs::write(dir.join("settings.conf"), "wrap=true").unwrap();
        adopt(&root);
        assert_eq!(std::fs::read_to_string(dir.join("settings.conf")).unwrap(), "wrap=true");
        assert_eq!(
            std::fs::read_to_string(root.join(OLD).join("settings.conf")).unwrap(),
            "wrap=false"
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
