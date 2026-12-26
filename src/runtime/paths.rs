//! Where the program keeps the files that belong to it.
//!
//! The directory carries the program's name. All writes go under it.

use std::path::{Path, PathBuf};

/// The directory this program's own files live in, under the profile directory.
pub const DIR: &str = "silens";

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn naming_a_path_does_not_touch_disk() {
        let root = std::env::temp_dir().join(format!("silens-paths-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(under(&root), root.join(DIR));
        assert!(!root.join(DIR).exists());
    }
}
