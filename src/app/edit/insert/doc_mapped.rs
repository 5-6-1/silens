//! Editing a mapped document is not possible, so the mapped side only needs the read helpers the
//! rope already had: searching, and the parity tests that keep the two bodies telling the same
//! story about the same file.

use super::doc::Doc;
use super::mapped::Mapped;

/// Every match of `needle` inside `budget` bytes of the mapping.
///
/// The rope's `find_within` walks the same contract: byte ranges, an optional case-insensitive
/// match, and a budget so one query cannot stall a frame. A mapping has no index of its own, so
/// this scans the bytes directly — the operating system pages them in as it goes.
pub(crate) fn find(
    mapped: &Mapped, needle: &str, case: bool, budget: usize,
) -> Vec<(usize, usize)> {
    // An empty query matches nothing, and on a 500 MB mapping the old order paid for a copy of
    // the whole file before discovering that.
    if needle.is_empty() {
        return Vec::new();
    }
    let haystack = mapped.bytes();
    let haystack = &haystack[..haystack.len().min(budget)];
    let needle = if case { needle.to_owned() } else { needle.to_lowercase() };
    let mut matches = Vec::new();
    let mut from = 0;
    while let Some(offset) = find_from(haystack, &needle, case, from) {
        matches.push((offset, offset + needle.len()));
        from = offset + needle.len().max(1);
    }
    matches
}

/// The first match at or after `from`, mapping the match back onto the original bytes.
fn find_from(haystack: &[u8], needle: &str, case: bool, from: usize) -> Option<usize> {
    let needle_len = needle.len();
    if needle_len == 0 || haystack.len() < needle_len {
        return None;
    }
    let mut at = from;
    while at + needle_len <= haystack.len() {
        let candidate = &haystack[at..at + needle_len];
        let same = if case {
            candidate == needle.as_bytes()
        } else {
            candidate.eq_ignore_ascii_case(needle.as_bytes())
        };
        if same {
            return Some(at);
        }
        at += 1;
    }
    None
}

impl Doc {
    /// The word around a byte offset, as a byte range.
    ///
    /// The character under the offset decides: a word character selects its run, and anything
    /// else falls back to the run just before it (a caret at the end of a word still selects
    /// it). Between two non-word characters there is no word. On CJK text a run never ends, so
    /// it stops at punctuation, whitespace or the row edge.
    pub(crate) fn word_at(&self, offset: usize) -> Option<(usize, usize)> {
        let (row, column) = self.line_col(offset);
        // A window around the caret, not the row: an editor row can be a whole 500 MB line, and
        // double-clicking on one used to copy it. Word runs near the caret are short.
        let line = self.line_prefix(row, column.saturating_add(256));
        let start = self.index_of(row, 0);
        let local = offset.clamp(start, start + line.len()) - start;
        let is_word = |character: char| character.is_alphanumeric() || character == '_';
        let head = line[..local].chars().rev().take_while(|c| is_word(*c)).count();
        let tail = line[local..].chars().take_while(|c| is_word(*c)).count();
        if head == 0 && tail == 0 {
            return None;
        }
        let head_bytes: usize = line[..local].chars().rev().take(head).map(|c| c.len_utf8()).sum();
        let tail_bytes: usize = line[local..].chars().take(tail).map(|c| c.len_utf8()).sum();
        Some((start + local - head_bytes, start + local + tail_bytes))
    }
}

/// The previous character boundary, by stepping back over continuation bytes.
pub(crate) fn prev_char(doc: &Doc, offset: usize) -> usize {
    let mut at = offset.min(doc.len());
    while at > 0 {
        at -= 1;
        if doc.slice(at, at + 1).chars().next().is_some() {
            return at;
        }
    }
    0
}

/// The nearest character boundary at or before `offset`: what an offset from outside the program
/// has to become before the caret can sit on it.
pub(crate) fn snap(doc: &Doc, offset: usize) -> usize {
    let text = doc.slice(0, doc.len());
    let mut at = offset.min(text.len());
    while at > 0 && !text.is_char_boundary(at) {
        at -= 1;
    }
    at
}

/// The next character boundary, skipping continuation bytes.
pub(crate) fn next_char(doc: &Doc, offset: usize) -> usize {
    let len = doc.len();
    let mut at = offset.min(len);
    while at < len {
        at += 1;
        if doc.slice(at, (at + 4).min(len)).chars().next().is_some() {
            return at;
        }
    }
    len
}

/// Row and character column of a byte offset inside a mapping.
///
/// Before the background scan has reached the row, `line_start` answers with the file's length;
/// taking the smaller of the two keeps the slice well formed instead of counting nothing.
pub(crate) fn line_col(mapped: &Mapped, index: usize) -> (usize, usize) {
    let row = mapped.row_of(index as u64);
    let start = (mapped.line_start(row) as usize).min(index);
    // A 500 MB single-line file made a drag read all of it per frame; a column needs less.
    const COLUMN_WINDOW: usize = 200_000;
    let to = index.min(start.saturating_add(COLUMN_WINDOW));
    let column =
        mapped.slice(start as u64, to as u64).iter().filter(|byte| (**byte & 0xC0) != 0x80).count();
    (row, column)
}

/// Byte offset of a row and character column inside a mapping.
///
/// Only the characters up to the column are needed. Asking for the row itself copied it whole,
/// which on a 500 MB single line froze the window on a click.
pub(crate) fn index_of(mapped: &Mapped, line: usize, column: usize) -> usize {
    let start = mapped.line_start(line);
    let head = mapped.line_prefix(line, column.saturating_add(1));
    match head.char_indices().nth(column) {
        Some((offset, _)) => start as usize + offset,
        None => start as usize + head.len(),
    }
}

#[cfg(test)]
mod tests {
    use super::Doc;
    use crate::app::mapped::Mapped;
    #[test]
    fn an_offset_inside_a_character_snaps_back_to_its_start() {
        // A byte offset from outside the program can cut a character in half, and the editor has
        // no caret to put there: it moves to the boundary before it instead of panicking.
        let doc = Doc::new("点这里：例子\n".to_owned());
        let text = &doc;
        let inside = doc.slice(0, doc.len());
        let mid = inside.find('子').expect("the second character") + 1;
        assert!(!inside.is_char_boundary(mid), "the sample is cut inside a character");
        let snapped = super::snap(text, mid);
        assert!(inside.is_char_boundary(snapped));
        assert_eq!(snapped, mid - 1, "the boundary before the cut");
        assert_eq!(super::snap(text, doc.len() + 99), doc.len(), "past the end is the end");
    }

    #[test]
    fn a_search_reaches_the_last_bytes_of_a_mapping() {
        // The reader's complaint: the line was on screen and the search said nothing. The query
        // searched a prefix; a deep search has to cover the whole file.
        let dir = std::env::temp_dir().join("silens-search-tail");
        std::fs::create_dir_all(&dir).expect("temp dir");
        let path = dir.join("tail.txt");
        let mut text = "filler line of text\n".repeat(600_000);
        text.push_str("NEEDLE at the end\n");
        std::fs::write(&path, &text).expect("sample");
        let doc = mapped_doc(&path);

        assert!(
            doc.len() > 8 * 1024 * 1024,
            "the sample is bigger than a small budget: {}",
            doc.len()
        );
        let hits = doc.find_within("NEEDLE", false, usize::MAX);
        assert_eq!(hits.len(), 1, "deep search covers the whole file");
        let row = doc.line_col(hits[0].0).0;
        assert_eq!(row, 600_000, "and reports the row it found");
    }
    #[test]
    fn a_click_on_a_single_huge_row_is_answered_without_copying_it() {
        // The row is 8 MB of one line: a click at column 100 must not read the other 8 MB, or the
        // same click on a 500 MB row would freeze the window.
        let dir = std::env::temp_dir().join("silens-one-row");
        std::fs::create_dir_all(&dir).expect("temp dir");
        let path = dir.join("one-row.txt");
        std::fs::write(&path, "x".repeat(8 * 1024 * 1024)).expect("sample");
        let doc = mapped_doc(&path);

        let started = std::time::Instant::now();
        let byte = doc.index_of(0, 100);
        let elapsed = started.elapsed();
        assert_eq!(byte, 100, "ASCII: one byte per column");
        assert!(elapsed.as_millis() < 50, "a click took {elapsed:?}");
        assert_eq!(doc.line_col(byte), (0, 100));
    }
    #[test]
    fn a_jump_lands_on_the_requested_row_of_a_mapped_file() {
        // What the jump dialog does: ask the model for row N's byte, not the loaded window's.
        let dir = std::env::temp_dir().join("silens-jump");
        std::fs::create_dir_all(&dir).expect("temp dir");
        let path = dir.join("rows.txt");
        std::fs::write(&path, "a row of text\n".repeat(50_000)).expect("sample");
        let doc = mapped_doc(&path);

        assert_eq!(doc.line_count(), 50_001, "the trailing newline opens one empty row");
        let byte = doc.index_of(40_000, 0);
        assert_eq!(doc.line_col(byte).0, 40_000, "the offset is on the requested row");
        assert_eq!(doc.line_col(byte).1, 0, "and at its first column");
        assert_eq!(byte, 40_000 * "a row of text\n".len(), "one line per row, exactly");
    }
    /// A document over the sample's mapping, with its index finished: the scan runs on its own
    /// thread, and a parity test that read half an index would be testing nothing.
    fn mapped_doc(path: &std::path::Path) -> Doc {
        let mapped = Mapped::open(path).expect("map");
        mapped.wait();
        Doc::from_mapped(std::sync::Arc::new(mapped))
    }

    use std::path::PathBuf;

    fn sample_path(name: &str, text: &str) -> PathBuf {
        let dir = std::env::temp_dir().join("silens-doc-mapped");
        std::fs::create_dir_all(&dir).expect("temp dir");
        // Unique per call: the tests run in parallel and must not share a sample file.
        static SAMPLES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let ticket = SAMPLES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path = dir.join(format!("{name}-{ticket}"));
        std::fs::write(&path, text).expect("write sample");
        path
    }

    /// The contract the whole change rests on: a mapped document and a rope built from the same
    /// bytes must answer identically, or the viewer shows a different file depending on size.
    #[test]
    fn a_mapped_document_and_a_rope_agree_line_by_line() {
        let text = "alpha 中文\nbeta ×2\n\ngamma\n";
        let path = sample_path("parity.txt", text);
        let rope = Doc::new(text.to_owned());
        let mapped = mapped_doc(&path);

        assert_eq!(rope.line_count(), mapped.line_count());
        assert_eq!(rope.len(), mapped.len());
        for row in 0..rope.line_count() {
            assert_eq!(rope.line_text(row), mapped.line_text(row), "row {row}");
            assert_eq!(rope.line_prefix(row, 40), mapped.line_prefix(row, 40), "row {row}");
        }
    }

    #[test]
    fn columns_survive_chinese_text_in_a_mapped_document() {
        let text = "第一行\n第二行\n";
        let path = sample_path("chinese.txt", text);
        let mapped = mapped_doc(&path);
        // "第" is three bytes; the second character starts at byte 3.
        assert_eq!(mapped.line_col(3), (0, 1));
        assert_eq!(mapped.index_of(1, 1), 13);
        assert_eq!(mapped.line_col(13), (1, 1));
    }

    #[test]
    fn a_selection_in_a_mapped_document_reads_across_rows() {
        let text = "one\ntwo\nthree\n";
        let path = sample_path("selection.txt", text);
        let mut mapped = mapped_doc(&path);
        mapped.select_all();
        assert_eq!(mapped.selected_text().as_deref(), Some(text));
    }

    #[test]
    fn edits_are_refused_rather_than_reverted() {
        let path = sample_path("readonly.txt", "keep me\n");
        let mut mapped = mapped_doc(&path);
        mapped.insert("lost");
        mapped.backspace();
        let _ = mapped.commit_current(&[crate::app::doc::TextEdit::new(0, 4, "gone")]);
        assert!(!mapped.undo());
        assert_eq!(mapped.slice(0, mapped.len()), "keep me\n");
    }

    #[test]
    fn a_search_finds_every_match_in_the_mapping() {
        let path = sample_path("find.txt", "needle one\nNEEDLE two\n");
        let mapped = mapped_doc(&path);
        assert_eq!(mapped.find("needle", false).len(), 2, "case-insensitive by default");
        assert_eq!(mapped.find("needle", true).len(), 1, "case-sensitive on request");
    }

    #[test]
    fn the_offset_of_the_last_row_is_the_start_of_its_text() {
        let path = sample_path("lastrow.txt", "aa\nbb\ncc\n");
        let mapped = mapped_doc(&path);
        // The trailing newline opens an empty last row, as the rope does.
        assert_eq!(mapped.line_count(), 4);
        assert_eq!(mapped.offset_of_last_row(), 9);
        assert_eq!(mapped.line_text(2), "cc");
    }
}
