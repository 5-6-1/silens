//! One text source, two backends: a file that fits in memory, and one that does not.
//!
//! Small files are not a special case — they are files whose whole text happens to be in
//! [`Whole`]. The viewer above this module draws one way for both, which is what keeps the
//! edit side and the render side pixel-identical.

use std::io;
use std::path::Path;

use ropey::Rope;

/// Files above this size are held in a rope; smaller ones whole.
pub(crate) const ROPE_THRESHOLD: usize = 256 * 1024;

/// Whether a file of this size should be roped.
pub(crate) fn should_use(size: u64) -> bool {
    size as usize > ROPE_THRESHOLD
}

/// A document's text, addressed by line.
pub(crate) trait TextSource {
    /// How many lines the document has; a trailing newline ends a line.
    fn line_count(&self) -> usize;

    /// Line `index` without its line break.
    fn line(&self, index: usize) -> String;

    /// At most `max_chars` characters of a line, from its start.
    ///
    /// A row can only show what the viewport is wide, and a very long line would
    /// otherwise be copied and laid out in full every frame.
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

    /// Byte ranges of every occurrence of `needle`, in order.
    fn find(&self, needle: &str, case: bool) -> Vec<(usize, usize)>;

    /// Character index of a byte offset.
    fn char_of_byte(&self, byte: usize) -> usize;

    /// The whole buffer: borrowed when it is a string, copied when it is a rope.
    fn text(&self) -> std::borrow::Cow<'_, str>;

    /// Byte offset of a character index, for slicing.
    fn byte_of_char(&self, index: usize) -> usize;
}

/// A file small enough to hold whole.
pub(crate) struct Whole {
    text: String,
    starts: Vec<usize>,
}

/// A file large enough to need a rope.
pub(crate) struct Roped {
    rope: Rope,
}

impl Whole {
    /// Byte offset of a character index, clamped to the buffer.
    fn byte_of(&self, index: usize) -> usize {
        self.text.char_indices().nth(index).map_or(self.text.len(), |(offset, _)| offset)
    }

    pub(crate) fn new(text: String) -> Self {
        let starts = line_starts(&text);
        Self { text, starts }
    }

    /// Read a whole file; only called for files below the window threshold.
    pub(crate) fn load(path: &Path) -> io::Result<Self> {
        Ok(Self::new(std::fs::read_to_string(path)?))
    }
}

impl Roped {
    /// A rope over text already in memory: used by the tests, and by any future "paste a
    /// large buffer" path.
    #[cfg(test)]
    pub(crate) fn load_from_str(text: &str) -> Self {
        Self { rope: ropey::Rope::from_str(text) }
    }

    pub(crate) fn load(path: &Path) -> io::Result<Self> {
        Ok(Self { rope: Rope::from_str(&std::fs::read_to_string(path)?) })
    }
}

impl TextSource for Whole {
    fn find(&self, needle: &str, case: bool) -> Vec<(usize, usize)> {
        super::doc_lines::find_all(&self.text, needle, case)
    }

    fn char_of_byte(&self, byte: usize) -> usize {
        let byte = byte.min(self.text.len());
        self.text[..byte].chars().count()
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
        let removed = self.text[start..end].to_owned();
        self.text.replace_range(start..end, "");
        self.starts = line_starts(&self.text);
        removed
    }

    fn text(&self) -> std::borrow::Cow<'_, str> {
        std::borrow::Cow::Borrowed(&self.text)
    }

    fn byte_of_char(&self, index: usize) -> usize {
        self.byte_of(index)
    }

    fn line_count(&self) -> usize {
        self.starts.len()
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

    fn line(&self, index: usize) -> String {
        let Some(&start) = self.starts.get(index) else {
            return String::new();
        };
        let end = self.starts.get(index + 1).copied().unwrap_or(self.text.len());
        trim_break(&self.text[start..end]).to_owned()
    }
}

impl TextSource for Roped {
    fn find(&self, needle: &str, case: bool) -> Vec<(usize, usize)> {
        if needle.is_empty() {
            return Vec::new();
        }
        let fold = |text: &str| if case { text.to_owned() } else { text.to_lowercase() };
        let needle = fold(needle);
        let overlap = needle.len().saturating_sub(1);
        let mut hits = Vec::new();
        let mut base = 0usize;
        let mut carry = String::new();
        for chunk in self.rope.chunks() {
            let window = format!("{carry}{chunk}");
            let window_base = base - carry.len();
            for (start, _) in super::doc_lines::find_iter(&fold(&window), &needle) {
                // Skip hits already reported from the previous chunk.
                if window_base + start + needle.len() <= base {
                    continue;
                }
                hits.push((window_base + start, window_base + start + needle.len()));
            }
            base += chunk.len();
            let keep = window.len().saturating_sub(overlap);
            carry = window[keep..].to_owned();
        }
        hits
    }

    fn char_of_byte(&self, byte: usize) -> usize {
        self.rope.byte_to_char(byte.min(self.rope.len_bytes()))
    }

    fn line_prefix(&self, index: usize, max_chars: usize) -> String {
        if index >= self.rope.len_lines() {
            return String::new();
        }
        let line = self.rope.line(index);
        let take = max_chars.min(line.len_chars());
        let mut out = String::with_capacity(take);
        for character in line.chars().take(take) {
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
        self.rope.len_chars()
    }

    fn line_col(&self, index: usize) -> (usize, usize) {
        let index = index.min(self.rope.len_chars());
        let line = self.rope.char_to_line(index);
        (line, index - self.rope.line_to_char(line))
    }

    fn index_of(&self, line: usize, column: usize) -> usize {
        let line = line.min(self.rope.len_lines().saturating_sub(1));
        let start = self.rope.line_to_char(line);
        let len = self.rope.line(line).len_chars().saturating_sub(1);
        start + column.min(len)
    }

    fn insert_at(&mut self, index: usize, text: &str) {
        let index = index.min(self.rope.len_chars());
        self.rope.insert(index, text);
    }

    fn remove_range(&mut self, from: usize, to: usize) -> String {
        let from = from.min(self.rope.len_chars());
        let to = to.min(self.rope.len_chars());
        if to <= from {
            return String::new();
        }
        let removed = self.rope.slice(from..to).to_string();
        self.rope.remove(from..to);
        removed
    }

    fn text(&self) -> std::borrow::Cow<'_, str> {
        std::borrow::Cow::Owned(self.rope.to_string())
    }

    fn byte_of_char(&self, index: usize) -> usize {
        self.rope.char_to_byte(index.min(self.rope.len_chars()))
    }

    fn line_count(&self) -> usize {
        self.rope.len_lines()
    }

    fn line(&self, index: usize) -> String {
        if index >= self.rope.len_lines() {
            return String::new();
        }
        let slice = self.rope.line(index);
        let mut out = String::with_capacity(slice.len_chars());
        for character in slice.chars() {
            if character == '\n' {
                break;
            }
            if character != '\r' {
                out.push(character);
            }
        }
        out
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

#[cfg(test)]
mod tests {
    use super::*;

    fn sources() -> Vec<Box<dyn TextSource>> {
        let text = "first\r\nsecond\n\n第四行\nlast".to_owned();
        vec![Box::new(Whole::new(text.clone())), Box::new(Roped { rope: Rope::from_str(&text) })]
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
        }
    }

    #[test]
    fn both_backends_find_the_same_matches() {
        // Build text long enough to span several rope chunks.
        let mut text = String::new();
        for index in 0..20_000 {
            text.push_str(&format!("line {index} needle here\n"));
        }
        let whole = Whole::new(text.clone());
        let roped = Roped::load_from_str(&text);
        let a = whole.find("needle", true);
        let b = roped.find("needle", true);
        assert_eq!(a.len(), 20_000);
        assert_eq!(a, b, "the rope must find the same byte ranges");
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
