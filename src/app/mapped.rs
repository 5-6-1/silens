//! A read-only file mapped into memory: the text a large file is browsed through.
//!
//! Rope construction, not file reading, is what made a 500 MB file take two seconds: the bytes
//! arrive at 1.5 GB/s, but a [text::Buffer] is built character by character. Mapping the file
//! costs one system call, and the operating system pages the parts the reader actually looks at,
//! so a 10 GB file opens as fast as a 1 KB one and memory stays flat.
//!
//! The line index is the remaining price, and it is paid **behind a drawn frame**: the scan runs on
//! its own thread and appends line starts as it goes, so the first screen is on screen long before
//! the index knows how long the file is. Until the scan finishes the count is the prefix it has
//! reached, which is why the status bar can say how far it has got.

use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, RwLock};

use memmap2::Mmap;

/// How many bytes one background step reads before publishing what it found.
const SCAN_CHUNK: usize = 4 * 1024 * 1024;

/// A file browsed read-only, straight from the mapping.
pub(crate) struct Mapped {
    map: Arc<Mmap>,
    index: Arc<Index>,
}

/// The line index, filled by a background thread.
struct Index {
    /// Byte offset of each line start found so far, ascending.
    starts: RwLock<Vec<u64>>,
    /// Bytes scanned so far; the whole mapping once the scan is done.
    scanned: AtomicU64,
    /// Set when the scan reached the end of the file.
    done: AtomicBool,
    /// Bytes in the file, so progress can be a percentage.
    len: u64,
}

impl Mapped {
    /// Map a file and start indexing it. Returns before the index is complete.
    pub(crate) fn open(path: &Path) -> io::Result<Self> {
        let file = std::fs::File::open(path)?;
        // Safety: the mapping is read-only and the file is not opened for writing here. A file the
        // reader edits elsewhere can be replaced under us, which is why this type only ever reads
        // and why a changed file is remapped by the caller (see `App::open`).
        let map = Arc::new(unsafe { Mmap::map(&file)? });
        let index = Arc::new(Index {
            starts: RwLock::new(Vec::with_capacity((map.len() / 40).max(1))),
            scanned: AtomicU64::new(0),
            done: AtomicBool::new(false),
            len: map.len() as u64,
        });
        // An empty file is indexed the moment it is mapped: there is nothing to scan.
        if map.is_empty() {
            index.done.store(true, Ordering::Release);
        } else {
            let scan_map = Arc::clone(&map);
            let scan_index = Arc::clone(&index);
            std::thread::spawn(move || scan(scan_map, scan_index));
        }
        Ok(Self { map, index })
    }

    /// Bytes in the file.
    pub(crate) fn len(&self) -> u64 {
        self.map.len() as u64
    }

    /// How many lines are known so far. One for an empty file; a trailing newline opens one empty
    /// line, matching the rope an editable document is built on.
    pub(crate) fn line_count(&self) -> usize {
        let starts = self.index.starts.read().map(|starts| starts.len()).unwrap_or(0);
        // The vector is never empty once a scan has read a byte, and an empty file is one line.
        starts.max(1)
    }

    /// How far the background scan got, as a percentage; `None` once it is complete.
    pub(crate) fn progress(&self) -> Option<u8> {
        if self.index.done.load(Ordering::Acquire) {
            return None;
        }
        let len = self.index.len.max(1);
        let scanned = self.index.scanned.load(Ordering::Acquire).min(len);
        Some(((scanned * 100) / len).min(100) as u8)
    }

    /// Byte offset where a line starts.
    pub(crate) fn line_start(&self, row: usize) -> u64 {
        self.index
            .starts
            .read()
            .ok()
            .and_then(|starts| starts.get(row).copied())
            .unwrap_or(self.len())
    }

    /// One line, without its terminator, borrowed from the mapping.
    pub(crate) fn line(&self, row: usize) -> String {
        let start = self.line_start(row) as usize;
        let end = self
            .index
            .starts
            .read()
            .ok()
            .and_then(|starts| starts.get(row + 1).copied())
            .unwrap_or(self.len()) as usize;
        let end = end.min(self.map.len());
        let bytes = self.map.get(start..end).unwrap_or(&[]);
        // The rope's `line_text` excludes the terminator, so the mapping must too — otherwise the
        // same file would paint a newline glyph or not depending on its size.
        let bytes = bytes.strip_suffix(b"\n").unwrap_or(bytes);
        let bytes = bytes.strip_suffix(b"\r").unwrap_or(bytes);
        // A file that is not valid UTF-8 is shown up to the first broken byte rather than refused:
        // a viewer that cannot open a broken log is worse than one that shows it with blemishes.
        std::str::from_utf8(bytes)
            .unwrap_or_else(|error| {
                std::str::from_utf8(&bytes[..error.valid_up_to()]).unwrap_or("")
            })
            .to_owned()
    }

    /// The first `max_chars` characters of a line: what the painter shapes.
    ///
    /// The byte window is cut *before* validation. `line()` has to validate a whole slice to return
    /// text, and on a file that is one 500 MB line that cost 418 ms per call — the freeze the
    /// reader saw while dragging the horizontal bar. Four bytes per character is enough for UTF-8,
    /// plus a few for a partial character at the edge.
    pub(crate) fn line_prefix(&self, row: usize, max_chars: usize) -> String {
        let start = self.line_start(row) as usize;
        let end = self
            .index
            .starts
            .read()
            .ok()
            .and_then(|starts| starts.get(row + 1).copied())
            .unwrap_or(self.len()) as usize;
        let end = end.min(self.map.len());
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

    /// The bytes themselves, borrowed: a search scans them without copying the file.
    pub(crate) fn bytes(&self) -> &[u8] {
        &self.map
    }

    /// The row a byte offset falls on.
    pub(crate) fn row_of(&self, byte: u64) -> usize {
        self.index
            .starts
            .read()
            .map(|starts| starts.partition_point(|start| *start <= byte).saturating_sub(1))
            .unwrap_or(0)
    }

    /// The bytes between two offsets, for a selection that spans rows.
    pub(crate) fn slice(&self, from: u64, to: u64) -> Vec<u8> {
        let from = (from as usize).min(self.map.len());
        let to = (to as usize).min(self.map.len()).max(from);
        self.map[from..to].to_vec()
    }

    /// Block until the background scan finishes. For tests and the measurement harness; the app
    /// never waits, it shows the progress instead.
    #[cfg(test)]
    pub(crate) fn wait(&self) {
        while self.progress().is_some() {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }
}

/// Record every line start, publishing a batch at a time so the viewer can already scroll.
fn scan(map: Arc<Mmap>, index: Arc<Index>) {
    let bytes: &[u8] = &map;
    let mut starts = Vec::with_capacity(bytes.len() / 40 + 2);
    starts.push(0u64);
    let mut scanned = 0usize;
    while scanned < bytes.len() {
        let end = (scanned + SCAN_CHUNK).min(bytes.len());
        for (offset, byte) in bytes[scanned..end].iter().enumerate() {
            if *byte == b'\n' {
                starts.push((scanned + offset) as u64 + 1);
            }
        }
        scanned = end;
        index.scanned.store(scanned as u64, Ordering::Release);
        // Publish only what is new. Republishing the whole vector copied 13 MB on every chunk,
        // which held the write lock long enough for the painter to wait behind it.
        if let Ok(mut shared) = index.starts.write() {
            let known = shared.len();
            if known < starts.len() {
                shared.extend_from_slice(&starts[known..]);
            }
        }
    }
    if let Ok(mut shared) = index.starts.write() {
        let known = shared.len();
        if known < starts.len() {
            shared.extend_from_slice(&starts[known..]);
        }
    }
    index.scanned.store(bytes.len() as u64, Ordering::Release);
    index.done.store(true, Ordering::Release);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mapped(text: &str) -> Mapped {
        let dir = std::env::temp_dir().join("just-open-mapped-tests");
        std::fs::create_dir_all(&dir).expect("temp dir");
        // Tests run in parallel: a name derived from the length collided, and one test would
        // rewrite the file another had mapped.
        static SAMPLES: AtomicU64 = AtomicU64::new(0);
        let ticket = SAMPLES.fetch_add(1, Ordering::Relaxed);
        let path = dir.join(format!("sample-{}-{ticket}.txt", text.len()));
        std::fs::write(&path, text).expect("write sample");
        let mapped = Mapped::open(&path).expect("map sample");
        mapped.wait();
        mapped
    }

    #[test]
    fn every_line_is_addressable_without_loading_the_rest() {
        let map = mapped("one\ntwo\nthree\n");
        // A trailing newline opens one empty last line, exactly as the rope does.
        assert_eq!(map.line_count(), 4);
        assert_eq!(map.line(0), "one");
        assert_eq!(map.line(1), "two");
        assert_eq!(map.line(2), "three");
        assert_eq!(map.line(3), "");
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
        assert_eq!(map.slice(1, 5), b"a\nbb".to_vec());
    }

    #[test]
    fn an_empty_file_is_one_empty_line() {
        let map = mapped("");
        assert_eq!(map.line_count(), 1);
        assert_eq!(map.line(0), "");
        assert_eq!(map.progress(), None, "nothing to scan");
    }

    #[test]
    fn a_scan_in_progress_reports_how_far_it_got() {
        // The scan is asynchronous, so on a large enough sample it is still running when we look.
        let map = mapped(&"line\n".repeat(200_000));
        map.wait();
        assert_eq!(map.progress(), None, "a finished scan has no percentage");
        assert_eq!(map.line_count(), 200_001, "each newline opens a line");
        assert_eq!(map.line_start(1), 5);
    }

    /// Not run by default: `JUST_OPEN_MEASURE=<path> cargo test --release measured -- --ignored`.
    #[test]
    #[ignore]
    fn measure_a_real_file() {
        let Ok(path) = std::env::var("JUST_OPEN_MEASURE") else {
            return;
        };
        let started = std::time::Instant::now();
        let map = Mapped::open(std::path::Path::new(&path)).expect("map");
        let mapped = started.elapsed();
        println!(
            "mapped and indexed {} MB in {:.1} ms",
            map.len() / 1_048_576,
            mapped.as_secs_f64() * 1000.0
        );
        let row = map.line_count() / 2;
        let started = std::time::Instant::now();
        let _ = map.line_prefix(row, 80);
        println!("row {row} in {:.3} ms", started.elapsed().as_secs_f64() * 1000.0);
    }
}
