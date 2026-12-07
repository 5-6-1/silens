//! How many bytes, in the unit a reader would use.
//!
//! The facts column of a picture and the facts column of a binary file both answer "how big is
//! this", and both wrote the same three-way branch: megabytes past a megabyte, kilobytes past a
//! thousand, bytes below that. Two copies meant two spellings — one said `939 字节` where the
//! other said `939 B` — so a reader comparing an icon with a log file had no way to tell whether
//! the difference in wording meant anything. This is the one copy, and it says `B`: that is what
//! the status strip says for the same number, and the strip is where the number is looked at
//! most.

/// Bytes as a reader reads them: megabytes past a megabyte, kilobytes below it.
pub(crate) fn bytes(size: u64) -> String {
    if size >= 1_048_576 {
        format!("{:.1} MB", size as f64 / 1_048_576.0)
    } else if size >= 1024 {
        format!("{:.1} KB", size as f64 / 1024.0)
    } else {
        format!("{size} B")
    }
}

#[cfg(test)]
mod tests {
    use super::bytes;

    #[test]
    fn a_size_reads_in_the_unit_a_person_would_use() {
        assert_eq!(bytes(0), "0 B");
        assert_eq!(bytes(512), "512 B");
        assert_eq!(bytes(1023), "1023 B");
        assert_eq!(bytes(1024), "1.0 KB");
        assert_eq!(bytes(1536), "1.5 KB");
        assert_eq!(bytes(3 * 1_048_576), "3.0 MB");
    }

    #[test]
    fn a_megabyte_is_a_thousand_and_twenty_four_kilobytes_not_a_million_bytes() {
        // The boundary is the binary one, so a file just under a mebibyte is not called `1024.0 KB`.
        assert_eq!(bytes(1_048_575), "1024.0 KB");
        assert_eq!(bytes(1_048_576), "1.0 MB");
    }
}
