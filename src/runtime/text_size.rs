//! Byte counts in the unit a reader would use: MB past 1 MiB, KB past 1 KiB, otherwise B.
//!
//! This is the shared conversion for byte-size text. The status strip, read-only notice and
//! loading summary still format some counts themselves; they are not all routed through here yet.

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
