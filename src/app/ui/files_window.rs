//! How much of a file is read before the rest is asked for: the window, and the head
//! that decides whether the bytes are text at all.

use crate::WINDOW_BYTES;

pub(crate) fn first_window_bytes() -> usize {
    std::env::var("JUST_OPEN_WINDOW")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(WINDOW_BYTES)
}

/// The first few kilobytes of a file, for deciding whether it is text at all.
///
/// `encoding::looks_binary` only looks at a sample anyway, and reading a gigabyte to answer a
/// question about its first pages is what made opening a big file feel slow.
const HEAD_BYTES: usize = 8 * 1024;

pub(crate) fn read_head(path: &std::path::Path) -> Option<Vec<u8>> {
    use std::io::Read;
    let mut buffer = vec![0u8; HEAD_BYTES];
    let mut file = std::fs::File::open(path).ok()?;
    let read = file.read(&mut buffer).ok()?;
    buffer.truncate(read);
    Some(buffer)
}

#[cfg(test)]
mod head_tests {
    use super::{HEAD_BYTES, read_head};

    fn sample(name: &str, bytes: usize) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(name);
        std::fs::write(&path, vec![b'a'; bytes]).expect("a file to read");
        path
    }

    #[test]
    fn only_the_head_of_a_file_is_read() {
        let path = sample("jo-head-big.txt", 200_000);
        let head = read_head(&path).expect("a head");
        assert_eq!(head.len(), HEAD_BYTES, "reading less than the sample would miss a binary");
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn a_missing_file_has_no_head() {
        let path = std::env::temp_dir().join("jo-head-missing.txt");
        let _ = std::fs::remove_file(&path);
        assert!(read_head(&path).is_none());
    }
}
