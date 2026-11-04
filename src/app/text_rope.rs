//! The rope backend: a document too large to hold as one `String`.
//!
//! ropey does the index arithmetic, so inserting at the far end of an 80 MB file is a few
//! pointer updates rather than a copy, and a search can walk the file chunk by chunk.

use std::borrow::Cow;
use std::io;
use std::path::Path;

use ropey::Rope;

use super::text_source::TextSource;

/// A file large enough to need a rope.
pub(crate) struct Roped {
    rope: Rope,
}

impl Roped {
    pub(crate) fn load(path: &Path) -> io::Result<Self> {
        Ok(Self { rope: Rope::from_str(&std::fs::read_to_string(path)?) })
    }

    /// A rope over text already in memory: used by the tests, and by any future "paste a
    /// large buffer" path.
    #[cfg(test)]
    pub(crate) fn load_from_str(text: &str) -> Self {
        Self { rope: Rope::from_str(text) }
    }
}

impl TextSource for Roped {
    fn line_count(&self) -> usize {
        self.rope.len_lines()
    }

    fn line(&self, index: usize) -> String {
        if index >= self.rope.len_lines() {
            return String::new();
        }
        let line = self.rope.line(index);
        let mut out = String::with_capacity(line.len_chars());
        for character in line.chars() {
            if character == '\n' {
                break;
            }
            if character != '\r' {
                out.push(character);
            }
        }
        out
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
        // The line's character count includes its break, which a column must not reach.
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

    fn text(&self) -> Cow<'_, str> {
        Cow::Owned(self.rope.to_string())
    }

    fn byte_of_char(&self, index: usize) -> usize {
        self.rope.char_to_byte(index.min(self.rope.len_chars()))
    }

    fn find(&self, needle: &str, case: bool, limit: usize, budget: usize) -> Vec<(usize, usize)> {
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
            for (start, _) in super::doc_lines::find_iter(
                &fold(&window),
                &needle,
                limit.saturating_sub(hits.len()),
            ) {
                // Skip hits already reported from the previous chunk.
                if window_base + start + needle.len() <= base {
                    continue;
                }
                hits.push((window_base + start, window_base + start + needle.len()));
            }
            if hits.len() >= limit || base > budget {
                break;
            }
            base += chunk.len();
            // The carry must start on a character boundary: trimming by bytes can land
            // inside a multi-byte character (a Chinese file does this at once).
            let mut keep = window.len().saturating_sub(overlap);
            while keep > 0 && !window.is_char_boundary(keep) {
                keep -= 1;
            }
            carry = window[keep..].to_owned();
        }
        hits
    }

    fn char_of_byte(&self, byte: usize) -> usize {
        self.rope.byte_to_char(byte.min(self.rope.len_bytes()))
    }
}
