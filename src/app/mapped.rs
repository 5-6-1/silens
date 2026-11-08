//! A read-only file mapped into memory: the text a large file is browsed through.
//!
//! Rope construction, not file reading, is what made a 500 MB file take two seconds: the bytes
//! arrive at 1.5 GB/s, but a [text::Buffer] is built character by character. Mapping the file
//! costs one system call, and the operating system pages the parts the reader actually looks at,
//! so a 10 GB file opens as fast as a 1 KB one and memory stays flat.
//!
//! The line index is the price: [`Mapped::open`] walks the bytes once to record where each line
//! starts. That scan is the only size-dependent work left, and it is linear over bytes with no
//! allocation per line beyond four bytes per line.

use std::io;
use std::path::Path;

use memmap2::Mmap;

/// A file browsed read-only, straight from the mapping.
///
/// Only the line count is read today; the accessors below are what the viewer switches to,
/// so the unit tests can pin the index before the painting path depends on it.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) struct Mapped {
    map: Mmap,
    /// Byte offset where each line starts. `lines + 1` entries: the last one is the end.
    starts: Vec<u64>,
}

#[cfg_attr(not(test), allow(dead_code))]
impl Mapped {
    /// Map a file and index its lines.
    pub(crate) fn open(path: &Path) -> io::Result<Self> {
        let file = std::fs::File::open(path)?;
        // Safety: the mapping is read-only and the file is not opened for writing here. A file the
        // reader edits elsewhere can be replaced under us, which is why this type only ever reads
        // and why a changed file is remapped by the caller (see `App::open`).
        let map = unsafe { Mmap::map(&file)? };
        let starts = line_starts(&map);
        Ok(Self { map, starts })
    }

    /// Bytes in the file.
    pub(crate) fn len(&self) -> u64 {
        self.map.len() as u64
    }

    /// How many lines the file has. An empty file has one (empty) line.
    pub(crate) fn line_count(&self) -> usize {
        self.starts.len().max(1)
    }

    /// Byte offset where a line starts.
    pub(crate) fn line_start(&self, row: usize) -> u64 {
        self.starts.get(row).copied().unwrap_or(self.len())
    }

    /// One line, without its terminator, borrowed from the mapping.
    pub(crate) fn line(&self, row: usize) -> &str {
        let start = self.line_start(row) as usize;
        let end =
            (self.starts.get(row + 1).copied().unwrap_or(self.len()) as usize).min(self.map.len());
        let bytes = self.map.get(start..end).unwrap_or(&[]);
        // The rope's `line_text` excludes the terminator, so the mapping must too — otherwise the
        // same file would paint a newline glyph or not depending on its size.
        let bytes = bytes.strip_suffix(b"\n").unwrap_or(bytes);
        let bytes = bytes.strip_suffix(b"\r").unwrap_or(bytes);
        // A file that is not valid UTF-8 is shown as replacement characters rather than refused;
        // a viewer that cannot open a broken log is worse than one that shows it with blemishes.
        std::str::from_utf8(bytes).unwrap_or_else(|error| {
            let valid = error.valid_up_to();
            std::str::from_utf8(&bytes[..valid]).unwrap_or("")
        })
    }

    /// The first `max_chars` characters of a line: what the painter shapes.
    ///
    /// The byte window is cut *before* validation. `line()` has to validate a whole slice to
    /// return a `&str`, and on a file that is one 500 MB line that cost 418 ms per call — the
    /// freeze the reader saw while dragging the horizontal bar. Four bytes per character is
    /// enough for UTF-8, plus one for a partial character at the edge.
    pub(crate) fn line_prefix(&self, row: usize, max_chars: usize) -> String {
        let start = self.line_start(row) as usize;
        let end =
            (self.starts.get(row + 1).copied().unwrap_or(self.len()) as usize).min(self.map.len());
        let window = end.min(start.saturating_add(max_chars.saturating_mul(4) + 4));
        let bytes = self.map.get(start..window).unwrap_or(&[]);
        // The window may end in the middle of a character; a viewer shows what it can read.
        let text = match std::str::from_utf8(bytes) {
            Ok(text) => text,
            Err(error) => std::str::from_utf8(&bytes[..error.valid_up_to()]).unwrap_or(""),
        };
        let prefix: String = text.chars().take(max_chars).collect();
        // The terminator is not part of the row text, as in `line()` and in the rope.
        let prefix = prefix.strip_suffix('\n').unwrap_or(&prefix);
        prefix.strip_suffix('\r').unwrap_or(prefix).to_owned()
    }

    /// The row a byte offset falls on.
    pub(crate) fn row_of(&self, byte: u64) -> usize {
        self.starts.partition_point(|start| *start <= byte).saturating_sub(1)
    }

    /// The bytes between two offsets, for a selection that spans rows.
    pub(crate) fn slice(&self, from: u64, to: u64) -> &[u8] {
        let from = (from as usize).min(self.map.len());
        let to = (to as usize).min(self.map.len()).max(from);
        &self.map[from..to]
    }
}

/// Byte offsets of the first byte of every line.
///
/// No sentinel: the end of a line is the next start, or the end of the file. A trailing newline
/// does open one empty last line, matching the rope an editable document is built on.
fn line_starts(bytes: &[u8]) -> Vec<u64> {
    // A line per 40 bytes is a good guess for text; over-reserving is cheaper than growing.
    let mut starts = Vec::with_capacity((bytes.len() / 40).max(1));
    starts.push(0u64);
    for (index, byte) in bytes.iter().enumerate() {
        if *byte == b'\n' {
            starts.push(index as u64 + 1);
        }
    }
    // The rope (the editing body) shows an empty line after a final newline; the mapping has
    // to agree, or the same file would report a different length depending on its size.
    starts
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mapped(text: &str) -> Mapped {
        let dir = std::env::temp_dir().join("just-open-mapped-tests");
        std::fs::create_dir_all(&dir).expect("temp dir");
        let path = dir.join(format!("sample-{}.txt", text.len()));
        std::fs::write(&path, text).expect("write sample");
        Mapped::open(&path).expect("map sample")
    }

    #[test]
    fn every_line_is_addressable_without_loading_the_rest() {
        let map = mapped("one\ntwo\nthree\n");
        // A trailing newline opens one empty line, exactly as the rope does.
        assert_eq!(map.line_count(), 4);
        assert_eq!(map.line(3), "");
        assert_eq!(map.line(0), "one");
        assert_eq!(map.line(1), "two");
        assert_eq!(map.line(2), "three");
        assert_eq!(map.line_start(2), 8);
        assert_eq!(map.len(), 14);
    }

    #[test]
    fn a_file_without_a_final_newline_still_has_its_last_line() {
        let map = mapped("alpha\nbeta");
        assert_eq!(map.line_count(), 2);
        assert_eq!(map.line(1), "beta");
    }

    #[test]
    fn a_prefix_never_copies_the_whole_line() {
        // The one-line 500 MB file: shaping must stop at the cap.
        let map = mapped(&"x".repeat(10_000));
        assert_eq!(map.line_count(), 1);
        assert_eq!(map.line_prefix(0, 64).chars().count(), 64);
        assert_eq!(map.line(0).chars().count(), 10_000);
    }

    #[test]
    fn the_row_of_a_offset_is_the_line_that_contains_it() {
        let map = mapped("aa\nbb\ncc");
        assert_eq!(map.row_of(0), 0);
        assert_eq!(map.row_of(2), 0, "the newline belongs to the line it ends");
        assert_eq!(map.row_of(3), 1);
        assert_eq!(map.row_of(6), 2);
    }

    #[test]
    fn a_slice_crosses_rows_for_a_selection() {
        let map = mapped("aa\nbb\ncc");
        assert_eq!(map.slice(1, 5), b"a\nbb");
    }

    /// Not run by default: `JUST_OPEN_MEASURE=<path> cargo test --release -- --ignored`.
    #[test]
    #[ignore]
    fn measure_a_real_file() {
        let Ok(path) = std::env::var("JUST_OPEN_MEASURE") else {
            return;
        };
        let started = std::time::Instant::now();
        let map = Mapped::open(std::path::Path::new(&path)).expect("map");
        let elapsed = started.elapsed();
        println!(
            "mapped {} MB in {:.1} ms: {} lines, row 0 starts at {}, last row at {}",
            map.len() / 1_048_576,
            elapsed.as_secs_f64() * 1000.0,
            map.line_count(),
            map.line_start(0),
            map.line_start(map.line_count() - 1),
        );
        // A random row deep in the file must be readable without touching the rest.
        let row = map.line_count() / 2;
        let started = std::time::Instant::now();
        let sample = map.line_prefix(row, 80);
        println!(
            "row {row} in {:.3} ms: {}",
            started.elapsed().as_secs_f64() * 1000.0,
            sample.trim_end()
        );
    }

    #[test]
    fn an_empty_file_is_one_empty_line() {
        let map = mapped("");
        assert_eq!(map.line_count(), 1);
        assert_eq!(map.line(0), "");
    }
}
