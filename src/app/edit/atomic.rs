//! Putting a file on disk in one step: the temporary name, and the rename that commits it.
//!
//! `std::fs::write` truncates first, so a process that dies mid-write leaves a shortened file and
//! the tab's text becomes the only copy. Everything here is about not being able to observe that
//! state: same volume, one rename, temp name removed on every failure.

/// Write `bytes` to `path` so that a crash leaves either the old file or the new one, never half
/// of either.
///
/// `std::fs::write` truncates first: a process that dies during the write leaves a file that is
/// shorter than what it was, and the tab's text is then the only copy. The temp file goes beside
/// the target (same volume, so the rename is atomic) and `rename` replaces the old name in one
/// step.
pub(crate) fn write_atomically(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut temporary = path.to_path_buf();
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "just-open".to_owned());
    temporary.set_file_name(format!(".{name}.{}.tmp", std::process::id()));
    if let Err(error) = std::fs::write(&temporary, bytes) {
        let _ = std::fs::remove_file(&temporary);
        return Err(error);
    }
    if let Err(error) = std::fs::rename(&temporary, path) {
        let _ = std::fs::remove_file(&temporary);
        return Err(error);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    /// The bytes reach the name in one step, and the temporary name does not survive.
    #[test]
    fn a_write_replaces_the_file_and_leaves_no_temporary_behind() {
        let dir = std::env::temp_dir().join(format!("jo-atomic-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a fixture directory");
        let target = dir.join("note.txt");
        std::fs::write(&target, b"first\n").expect("the original file");

        super::write_atomically(&target, b"second\n").expect("the write");

        assert_eq!(std::fs::read(&target).expect("the file"), b"second\n");
        let left: Vec<String> = std::fs::read_dir(&dir)
            .expect("the directory")
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .filter(|name| name != "note.txt")
            .collect();
        assert!(left.is_empty(), "the temporary name survived the write: {left:?}");
        std::fs::remove_dir_all(dir).expect("clean up the fixture");
    }
}
