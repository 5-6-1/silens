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

    /// Bytes in a row, terminator included — the cost of reaching its end without reading it.
    pub(crate) fn line_bytes(&self, row: usize) -> usize {
        let starts = self.index.starts.read().ok();
        let end =
            starts.as_ref().and_then(|starts| starts.get(row + 1).copied()).unwrap_or(self.len())
                as usize;
        end.min(self.len() as usize).saturating_sub(self.line_start(row) as usize)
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

    /// A window into a row: `max_chars` characters from `from`, without copying what came before.
    ///
    /// Skipping still walks the bytes, but it walks them one at a time instead of building a
    /// `String` of everything skipped: the page scrolls to column 300 000 000 without allocating
    /// 300 MB first. The window itself is cut on a byte multiple of four, the widest a UTF-8
    /// character can be here, so the window never has to re-read.
    pub(crate) fn line_window(&self, row: usize, from: usize, max_chars: usize) -> String {
        let start = self.line_start(row) as usize;
        let end = self
            .index
            .starts
            .read()
            .ok()
            .and_then(|starts| starts.get(row + 1).copied())
            .unwrap_or(self.len()) as usize;
        let end = end.min(self.map.len());
        if from == 0 {
            return self.line_prefix(row, max_chars);
        }
        // Walk characters up to the window, then read the window in one slice.
        let bytes = self.map.get(start..end).unwrap_or(&[]);
        let mut skipped = 0usize;
        let mut at = 0usize;
        while skipped < from && at < bytes.len() {
            // A byte that is not a continuation byte starts a character.
            if (bytes[at] & 0xC0) != 0x80 {
                skipped += 1;
            }
            at += 1;
        }
        let window = end.min(start + at);
        let bytes = self.map.get(window..end.min(window + max_chars.saturating_mul(4) + 4));
        let bytes = bytes.unwrap_or(&[]);
        let text = match std::str::from_utf8(bytes) {
            Ok(text) => text,
            Err(error) => std::str::from_utf8(&bytes[..error.valid_up_to()]).unwrap_or(""),
        };
        let window_text: String = text.chars().take(max_chars).collect();
        let window_text = window_text.strip_suffix('\n').unwrap_or(&window_text);
        window_text.strip_suffix('\r').unwrap_or(window_text).to_owned()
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
#[path = "mapped_tests.rs"]
mod mapped_tests;
