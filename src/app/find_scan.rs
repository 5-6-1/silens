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
                        // (start, end), like every other match list in the app: the band
                        // paints `end - start` characters, and a length here made it paint
                        // nothing at all.
                        hits.push((start, start + needle.len()));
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

/// A search that walks the document a window per frame.
///
/// A rope cannot be shared with a worker, so the alternative to freezing is stepping: each
/// frame reads one window, finds what it can, and remembers where it stopped. The reader sees
/// hits appear and keeps a responsive window, at the cost of the search taking frames.
pub(crate) struct Stepped {
    query: String,
    case: bool,
    /// Bytes already searched.
    cursor: usize,
    /// Bytes in the document when the search started.
    total: usize,
    hits: Vec<(usize, usize)>,
}

impl Stepped {
    /// Start a search over a document of `total` bytes.
    pub(crate) fn start(query: &str, case: bool, total: usize) -> Self {
        Self { query: query.to_owned(), case, cursor: 0, total, hits: Vec::new() }
    }

    /// Whether this search answers the bar's current question.
    pub(crate) fn matches_query(&self, query: &str, case: bool) -> bool {
        self.query == query && self.case == case
    }

    /// Search the next `budget` bytes of `doc`. Returns whether it found the end.
    pub(crate) fn step(&mut self, doc: &super::doc::Doc, budget: usize) -> bool {
        if self.cursor >= self.total {
            return true;
        }
        // One needle-length of overlap keeps a match that straddles two steps.
        let overlap = self.query.len().saturating_sub(1);
        let end = (self.cursor + budget).min(self.total);
        let from = self.cursor;
        let text = doc.bytes_in(from, (end + overlap).min(self.total));
        let mut at = 0;
        while let Some(offset) = find(text.as_bytes(), self.query.as_bytes(), self.case, at) {
            let start = from + offset;
            if start + self.query.len() <= self.total {
                self.hits.push((start, start + self.query.len()));
            }
            at = offset + self.query.len().max(1);
        }
        self.cursor = end;
        self.cursor >= self.total
    }

    /// Matches found so far.
    pub(crate) fn hits(&self) -> &[(usize, usize)] {
        &self.hits
    }

    /// Bytes searched so far and the total, for the counter.
    pub(crate) fn progress(&self) -> (usize, usize) {
        (self.cursor, self.total)
    }

    /// Whether the whole document has been searched.
    pub(crate) fn is_done(&self) -> bool {
        self.cursor >= self.total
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
mod steps {
    use super::*;

    #[test]
    fn a_stepped_search_reaches_past_the_old_budget() {
        // The complaint: an editable file could not find anything past 64 MB. Stepping has no
        // such limit — it just takes a few frames.
        let filler = "a line of editable text\n".repeat(400_000);
        let mut text = filler;
        text.push_str("NEEDLE at the end\n");
        let doc = crate::app::doc::Doc::new(text);
        // Past one 8 MB step, so reaching the match needs more than a single frame.
        assert!(doc.len() > 8 * 1024 * 1024, "the sample is several steps long: {}", doc.len());

        let mut step = Stepped::start("NEEDLE", false, doc.len());
        let mut frames = 0;
        while !step.is_done() {
            step.step(&doc, 8 * 1024 * 1024);
            frames += 1;
        }
        assert_eq!(step.hits().len(), 1, "the match at the end was found");
        assert!(frames > 1, "it took several frames, not one freeze");
    }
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
    fn a_hit_is_a_start_and_an_end() {
        // The band paints `end - start` characters. A length in the second slot made it paint
        // nothing: the difference underflowed and the band was skipped for every hit.
        let text = "xxxxNEEDLExxxx\n";
        let mut scan = Scan::start(mapped(text), "NEEDLE", false);
        while !scan.is_done() {
            scan.drain();
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        scan.drain();
        let (start, end) = scan.hits()[0];
        assert_eq!(start, 4);
        assert_eq!(end - start, 6, "the second value is an end offset");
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
/// Whether the first character of `text` makes a match part of a longer word.
pub(crate) fn is_word(text: &str) -> bool {
    text.chars().next().is_some_and(|c| c.is_alphanumeric() || c == '_')
}
#[cfg(test)]
mod word_tests {
    use super::is_word;

    #[test]
    fn a_word_character_is_what_double_click_would_take() {
        assert!(is_word("a"));
        assert!(is_word("7"));
        assert!(is_word("_"));
        assert!(is_word("中"), "CJK has no spaces to lean on");
        assert!(!is_word(" "));
        assert!(!is_word("."));
        assert!(!is_word(""), "the end of the document is not a word");
    }
}
