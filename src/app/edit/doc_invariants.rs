//! Property tests for the three coordinate systems: bytes, characters and rows.
//!
//! Every bug of this class that has reached a screenshot — a band painted beside its word, a jump
//! landing one line off, a column counted through a `\r` — was a disagreement between
//! [`Doc::line_col`] (row + character column), [`Doc::index_of`] (row + column back to a byte) and
//! [`Doc::find`] (byte offsets). A hand-written example catches only the case someone thought of, so
//! these tests build the awkward inputs instead: CRLF, lone CR, CJK, emoji, empty lines, a trailing
//! newline, and one extremely long line, then check the round trips on every one of them.
//!
//! The generator is a small LCG rather than a crate: reproducibility matters more than quality, and
//! the seed is printed on failure so a case can be reproduced verbatim.

use super::*;

fn doc(text: &str) -> Doc {
    Doc::new(text.to_owned())
}

/// A deterministic generator: the same seed always builds the same document.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        // Numerical Recipes' LCG; the constants are the classic ones, chosen for spread on the low
        // bits, which is what `%` uses here.
        self.0 =
            self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }

    fn pick<'a, T>(&mut self, choices: &'a [T]) -> &'a T {
        &choices[(self.next() % choices.len() as u64) as usize]
    }
}

/// Text fragments that have caused trouble, plus the plain ones they must not break.
const PIECES: &[&str] = &[
    "alpha",
    "TARGET",
    "x",
    "",
    "   ",
    "中文",
    "多字节汉字",
    "😀",
    "e\u{301}",
    "\t",
    "a b",
    "0",
    "rrrrrrrrrrrrrrrrrr",
];

const ENDINGS: &[&str] = &["\n", "\r\n", "\r"];

fn build(seed: u64) -> String {
    let mut rng = Rng(seed);
    let mut text = String::new();
    let lines = 1 + (rng.next() % 8) as usize;
    for index in 0..lines {
        let pieces = rng.next() % 4;
        for _ in 0..pieces {
            text.push_str(rng.pick(PIECES));
        }
        // The last line may end without a terminator, like a file that was never saved with one.
        if index + 1 < lines || rng.next().is_multiple_of(2) {
            text.push_str(rng.pick(ENDINGS));
        }
    }
    // Occasionally an enormous line: the shape that broke every per-row budget at once.
    if rng.next().is_multiple_of(5) {
        text.push_str(&"z".repeat(5_000));
        text.push('\n');
    }
    text
}

/// Every byte offset is a valid question, including the very end.
fn offsets(text: &str) -> Vec<usize> {
    let mut all: Vec<usize> = (0..=text.len()).step_by(1).collect();
    // A byte in the middle of a multi-byte character is not a legal caret; drop those.
    all.retain(|offset| text.is_char_boundary(*offset));
    all
}

#[test]
fn a_byte_offset_survives_the_trip_through_row_and_column() {
    for seed in 0..200u64 {
        let doc = doc(&build(seed));
        let text = doc.text();
        for offset in offsets(&text) {
            let (row, column) = doc.line_col(offset);
            let back = doc.index_of(row, column);
            assert_eq!(
                back, offset,
                "seed {seed}: offset {offset} became row {row} column {column} and back to {back}\n\
                 text: {text:?}"
            );
        }
    }
}

#[test]
fn a_match_reports_the_row_and_column_of_the_text_before_it() {
    // This is the CRLF bug: the hit came from file bytes, the column from the rope, and the band
    // therefore painted one character right of the word on every line.
    for seed in 0..200u64 {
        let doc = doc(&build(seed));
        let text = doc.text();
        for (start, end) in doc.find("TARGET", true) {
            assert!(end <= text.len(), "seed {seed}: hit past the end");
            let (row, column) = doc.line_col(start);
            let row_text = doc.line_text(row);
            let before: String = row_text.chars().take(column).collect();
            let expected = &text[..start];
            let line_start = expected.rfind(['\n', '\r']).map_or(0, |index| index + 1);
            assert_eq!(
                before,
                expected[line_start..],
                "seed {seed}: row {row} column {column} but the row reads {row_text:?}\n\
                 text: {text:?}"
            );
            // And the matched text itself is what the row holds at that column.
            let hit: String = row_text.chars().skip(column).take(end - start).collect();
            assert_eq!(hit, "TARGET", "seed {seed}: band would paint {hit:?}\ntext: {text:?}");
        }
    }
}

#[test]
fn a_match_never_spans_a_line_ending() {
    for seed in 0..200u64 {
        let doc = doc(&build(seed));
        let text = doc.text();
        for (start, end) in doc.find("TARGET", true) {
            let (row, _) = doc.line_col(start);
            let (end_row, _) = doc.line_col(end);
            assert_eq!(row, end_row, "seed {seed}: a hit crossed a line ending\ntext: {text:?}");
        }
    }
}

#[test]
fn the_last_row_exists_and_is_empty_after_a_trailing_newline() {
    // One empty last row is what a caret at the end of the file means; the painter has to draw it.
    let doc = doc("one\ntwo\n");
    assert_eq!(doc.line_count(), 3);
    assert_eq!(doc.line_text(2), "");
    assert_eq!(doc.line_col(doc.len()), (2, 0));
}

#[test]
fn a_tab_takes_one_column_however_wide_it_draws() {
    // The column is a character count; the painter turns it into an x. Mixing the two is what put
    // a band beside its word on tab-indented files.
    let doc = doc("\tTARGET\n");
    let (_, column) = doc.line_col(1);
    assert_eq!(column, 1);
    assert_eq!(doc.index_of(0, 1), 1);
}
