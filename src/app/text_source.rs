//! One text source, two backends: a file that fits in memory, and one that does not.
//!
//! Small files are not a special case — they are files whose whole text happens to be in
//! [`Whole`]. The viewer above this module draws one way for both, which is what keeps the
//! edit side and the render side pixel-identical.
//!
//! Indices are **characters** everywhere: that is what a caret is, and it keeps multi-byte
//! text correct by construction.

use std::borrow::Cow;
use std::io;
use std::path::Path;

/// Files above this size are held in a rope; smaller ones whole.
pub(crate) const ROPE_THRESHOLD: usize = 256 * 1024;

/// Whether a file of this size should be roped.
pub(crate) fn should_use(size: u64) -> bool {
    size as usize > ROPE_THRESHOLD
}

/// A document's text: readable by line, editable in place, searchable as a whole.
pub(crate) trait TextSource {
    /// How many lines the document has; a trailing newline ends a line.
    fn line_count(&self) -> usize;

    /// Line `index` without its line break.
    fn line(&self, index: usize) -> String;

    /// At most `max_chars` characters of a line, from its start.
    ///
    /// A row can only show what the viewport is wide, and a very long line would otherwise
    /// be copied and laid out in full every frame.
    fn line_prefix(&self, index: usize, max_chars: usize) -> String;

    /// How many characters the buffer holds.
    fn char_count(&self) -> usize;

    /// Line and column of a character index, both zero based.
    fn line_col(&self, index: usize) -> (usize, usize);

    /// Character index of a line start plus a column, clamped to the line.
    fn index_of(&self, line: usize, column: usize) -> usize;

    /// Insert text at a character index.
    fn insert_at(&mut self, index: usize, text: &str);

    /// Remove characters `from..to` and return what was removed.
    fn remove_range(&mut self, from: usize, to: usize) -> String;

    /// The whole buffer: borrowed when it is a string, copied when it is a rope.
    fn text(&self) -> Cow<'_, str>;

    /// Byte offset of a character index, for slicing.
    fn byte_of_char(&self, index: usize) -> usize;

    /// Byte ranges of occurrences of `needle` within `budget` bytes of the start.
    ///
    /// The budget keeps an incremental search cheap on a huge file; the caller raises it when
    /// the reader asks for the whole document.
    fn find(&self, needle: &str, case: bool, limit: usize, budget: usize) -> Vec<(usize, usize)>;

    /// Character index of a byte offset.
    fn char_of_byte(&self, byte: usize) -> usize;
}

/// A file small enough to hold whole.
pub(crate) struct Whole {
    text: String,
    starts: Vec<usize>,
}

impl Whole {
    pub(crate) fn new(text: String) -> Self {
        let starts = line_starts(&text);
        Self { text, starts }
    }

    /// Read a whole file; only called for files below the window threshold.
    pub(crate) fn load(path: &Path) -> io::Result<Self> {
        Ok(Self::new(std::fs::read_to_string(path)?))
    }

    /// Byte offset of a character index, clamped to the buffer.
    fn byte_of(&self, index: usize) -> usize {
        self.text.char_indices().nth(index).map_or(self.text.len(), |(offset, _)| offset)
    }
}

impl TextSource for Whole {
    fn line_count(&self) -> usize {
        self.starts.len()
    }

    fn line(&self, index: usize) -> String {
        let Some(&start) = self.starts.get(index) else {
            return String::new();
        };
        let end = self.starts.get(index + 1).copied().unwrap_or(self.text.len());
        trim_break(&self.text[start..end]).to_owned()
    }

    fn line_prefix(&self, index: usize, max_chars: usize) -> String {
        let Some(&start) = self.starts.get(index) else {
            return String::new();
        };
        let end = self.starts.get(index + 1).copied().unwrap_or(self.text.len());
        let slice = &self.text[start..end];
        let mut out = String::with_capacity(max_chars.min(slice.len()));
        for character in slice.chars().take(max_chars) {
            if character == '\n' {
                break;
            }
            if character != '\r' {
                out.push(character);
            }
        }
        out
    }

    fn char_count(&self) -> usize {
        self.text.chars().count()
    }

    fn line_col(&self, index: usize) -> (usize, usize) {
        super::doc_lines::line_col(&self.text, index)
    }

    fn index_of(&self, line: usize, column: usize) -> usize {
        super::doc_lines::index_of(&self.text, line, column)
    }

    fn insert_at(&mut self, index: usize, text: &str) {
        let byte = self.byte_of(index);
        self.text.insert_str(byte, text);
        self.starts = line_starts(&self.text);
    }

    fn remove_range(&mut self, from: usize, to: usize) -> String {
        let start = self.byte_of(from);
        let end = self.byte_of(to);
        if end <= start {
            return String::new();
        }
        let removed = self.text[start..end].to_owned();
        self.text.replace_range(start..end, "");
        self.starts = line_starts(&self.text);
        removed
    }

    fn text(&self) -> Cow<'_, str> {
        Cow::Borrowed(&self.text)
    }

    fn byte_of_char(&self, index: usize) -> usize {
        self.byte_of(index)
    }

    fn find(&self, needle: &str, case: bool, limit: usize, budget: usize) -> Vec<(usize, usize)> {
        let mut end = budget.min(self.text.len());
        while end > 0 && !self.text.is_char_boundary(end) {
            end -= 1;
        }
        super::doc_lines::find_all(&self.text[..end], needle, case, limit)
    }

    fn char_of_byte(&self, byte: usize) -> usize {
        let byte = byte.min(self.text.len());
        self.text[..byte].chars().count()
    }
}

/// Byte offsets of every line start, in one linear pass.
fn line_starts(text: &str) -> Vec<usize> {
    let mut starts = vec![0];
    starts.extend(
        text.bytes().enumerate().filter(|(_, byte)| *byte == b'\n').map(|(index, _)| index + 1),
    );
    starts
}

/// Drop a trailing `\n` or `\r\n`.
fn trim_break(line: &str) -> &str {
    line.strip_suffix('\n').map_or(line, |rest| rest.strip_suffix('\r').unwrap_or(rest))
}

pub(crate) use super::text_rope::Roped;

#[cfg(test)]
mod tests {
    use super::*;

    fn sources() -> Vec<Box<dyn TextSource>> {
        let text = "first\r\nsecond\n\n第四行\nlast".to_owned();
        vec![Box::new(Whole::new(text.clone())), Box::new(Roped::load_from_str(&text))]
    }

    #[test]
    fn both_backends_agree_line_by_line() {
        for source in sources() {
            assert_eq!(source.line_count(), 5);
            assert_eq!(source.line(0), "first");
            assert_eq!(source.line(1), "second");
            assert_eq!(source.line(2), "");
            assert_eq!(source.line(3), "第四行");
            assert_eq!(source.line(4), "last");
            assert_eq!(source.char_count(), "first\r\nsecond\n\n第四行\nlast".chars().count());
        }
    }

    #[test]
    fn a_trailing_newline_ends_a_line() {
        let whole = Whole::new("one\ntwo\n".to_owned());
        assert_eq!(whole.line_count(), 3);
        assert_eq!(whole.line(2), "");
    }

    #[test]
    fn both_backends_find_the_same_matches() {
        // Long enough to span several rope chunks.
        let mut text = String::new();
        for index in 0..20_000 {
            text.push_str(&format!("line {index} needle here\n"));
        }
        let whole = Whole::new(text.clone());
        let roped = Roped::load_from_str(&text);
        let a = whole.find("needle", true, 50_000, usize::MAX);
        let b = roped.find("needle", true, 50_000, usize::MAX);
        assert_eq!(a.len(), 20_000);
        assert_eq!(a, b, "the rope must find the same byte ranges");
    }

    #[test]
    fn a_chinese_search_spans_chunk_boundaries() {
        let mut text = String::new();
        for index in 0..30_000 {
            text.push_str(&format!("第 {index} 行：中文内容 needle 结尾\n"));
        }
        let whole = Whole::new(text.clone());
        let roped = Roped::load_from_str(&text);
        let a = whole.find("needle", true, 50_000, usize::MAX);
        let b = roped.find("needle", true, 50_000, usize::MAX);
        assert_eq!(a.len(), 30_000);
        assert_eq!(a, b, "the rope must agree with the string over CJK text");
    }

    #[test]
    fn a_budget_bounds_the_search() {
        let mut text = String::new();
        for index in 0..10_000 {
            text.push_str(&format!("line {index} needle\n"));
        }
        let roped = Roped::load_from_str(&text);
        let all = roped.find("needle", true, 50_000, usize::MAX);
        let bounded = roped.find("needle", true, 50_000, 10_000);
        assert_eq!(all.len(), 10_000);
        assert!(bounded.len() < all.len(), "the budget stops the scan early");
        assert!(!bounded.is_empty());
    }

    #[test]
    fn a_byte_offset_maps_back_to_the_same_character() {
        let text = "第一行\n第二行\n第三行".to_owned();
        let whole = Whole::new(text.clone());
        let roped = Roped::load_from_str(&text);
        let byte = text.find('三').expect("found");
        assert_eq!(whole.char_of_byte(byte), roped.char_of_byte(byte));
    }
}
