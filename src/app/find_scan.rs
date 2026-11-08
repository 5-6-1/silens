//! Searching a mapped file: the scan runs on its own thread and streams hits.
//!
//! A rope file is searched in the frame — it is already in memory and a prefix budget keeps the
//! pause short. A mapping is different: 500 MB takes ~2 s to walk, and doing that in the frame
//! froze the window and left the find bar showing `0/0` until it finished. So the scan is a job:
//! it reads the same `Arc<Mmap>` the painter reads, sends matches in batches, and reports how far
//! it got. The bar fills in as hits arrive, which is also the progress the reader needs.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::mapped::Mapped;

/// How many bytes one worker step covers before reporting.
const STEP: usize = 4 * 1024 * 1024;

/// A search running over a mapping.
pub(crate) struct Scan {
    query: String,
    case: bool,
    /// Matches found so far, in document order.
    hits: Vec<(usize, usize)>,
    /// Bytes scanned, for the progress line.
    scanned: Arc<AtomicUsize>,
    /// Total bytes the scan will cover.
    total: usize,
    /// Receives batches of `(start, len)` pairs; `None` once the worker finished.
    batches: std::sync::mpsc::Receiver<Vec<(usize, usize)>>,
    done: bool,
}

impl Scan {
    /// Start searching `mapped` for `query`.
    pub(crate) fn start(mapped: Arc<Mapped>, query: &str, case: bool) -> Self {
        let total = mapped.len() as usize;
        let scanned = Arc::new(AtomicUsize::new(0));
        let (send, batches) = std::sync::mpsc::channel();
        let needle = if case { query.to_owned() } else { query.to_lowercase() };
        let progress = Arc::clone(&scanned);
        std::thread::spawn(move || {
            let bytes = mapped.bytes();
            let mut from = 0;
            // Overlap so a match that straddles two steps is still found: the step advances by
            // `STEP` but each batch scans a needle-length further.
            let overlap = needle.len().saturating_sub(1);
            while from < bytes.len() {
                let end = (from + STEP).min(bytes.len());
                let scan_end = (end + overlap).min(bytes.len());
                let mut hits = Vec::new();
                let window = &bytes[from..scan_end];
                let mut at = 0;
                while let Some(offset) = find(window, needle.as_bytes(), case, at) {
                    let start = from + offset;
                    if start + needle.len() <= bytes.len() {
                        hits.push((start, needle.len()));
                    }
                    at = offset + needle.len().max(1);
                }
                progress.store(end, Ordering::Release);
                if send.send(hits).is_err() {
                    return;
                }
                from = end;
            }
        });
        Self {
            query: query.to_owned(),
            case,
            hits: Vec::new(),
            scanned,
            total,
            batches,
            done: false,
        }
    }

    /// Whether this scan answers the same question the bar is asking.
    pub(crate) fn matches_query(&self, query: &str, case: bool) -> bool {
        self.query == query && self.case == case
    }

    /// Take whatever the worker produced since the last frame. Returns whether anything arrived.
    pub(crate) fn drain(&mut self) -> bool {
        let mut arrived = false;
        while let Ok(batch) = self.batches.try_recv() {
            self.hits.extend(batch);
            arrived = true;
        }
        // A disconnected channel means the worker is finished.
        if !self.done && self.batches.try_recv().is_err() {
            let scanned = self.scanned.load(Ordering::Acquire);
            if scanned >= self.total {
                self.done = true;
            }
        }
        arrived
    }

    /// Matches found so far.
    pub(crate) fn hits(&self) -> &[(usize, usize)] {
        &self.hits
    }

    /// Bytes scanned so far and the total, for the progress line.
    pub(crate) fn progress(&self) -> (usize, usize) {
        (self.scanned.load(Ordering::Acquire), self.total)
    }

    /// Whether the scan reached the end of the file.
    pub(crate) fn is_done(&self) -> bool {
        self.done
    }
}

/// The first match of `needle` at or after `from`, scanning case-sensitively or not.
fn find(haystack: &[u8], needle: &[u8], case: bool, from: usize) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    let last = haystack.len() - needle.len();
    let mut at = from.min(last + 1);
    while at <= last {
        let candidate = &haystack[at..at + needle.len()];
        let same = if case { candidate == needle } else { candidate.eq_ignore_ascii_case(needle) };
        if same {
            return Some(at);
        }
        at += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mapped(text: &str) -> Arc<Mapped> {
        let dir = std::env::temp_dir().join("just-open-find-scan");
        std::fs::create_dir_all(&dir).expect("temp dir");
        let path = dir.join(format!("scan-{}.txt", text.len()));
        std::fs::write(&path, text).expect("sample");
        let mapped = Mapped::open(&path).expect("map");
        while mapped.progress().is_some() {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        Arc::new(mapped)
    }

    #[test]
    fn a_scan_finds_every_match_and_finishes() {
        let text = "alpha needle\nbeta NEEDLE\ngamma needle\n";
        let mut scan = Scan::start(mapped(text), "needle", false);
        while !scan.is_done() {
            scan.drain();
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        scan.drain();
        assert_eq!(scan.hits().len(), 3, "case-insensitive finds all three");
        let (scanned, total) = scan.progress();
        assert_eq!(scanned, total, "the scan reached the end");
    }

    #[test]
    fn a_match_straddling_a_step_is_still_found() {
        // The worker steps in 4 MB chunks; a needle placed across a boundary must survive.
        let mut text = "x".repeat(STEP - 3);
        text.push_str("needle");
        text.push('\n');
        let mut scan = Scan::start(mapped(&text), "needle", true);
        while !scan.is_done() {
            scan.drain();
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        scan.drain();
        assert_eq!(scan.hits().len(), 1);
        assert_eq!(scan.hits()[0].0, STEP - 3);
    }
}
