//! One text source, two backends: a file that fits in memory, and one that does not.
//!
//! Small files are not a special case — they are files whose whole text happens to be in
//! [`Whole`]. The viewer above this module draws one way for both, which is what keeps the
//! edit side and the render side pixel-identical.

use std::io;
use std::path::Path;

use ropey::Rope;

/// A document's text, addressed by line.
pub(crate) trait TextSource {
    /// The whole buffer in bytes.
    fn len_bytes(&self) -> usize;

    /// How many lines the document has; a trailing newline ends a line.
    fn line_count(&self) -> usize;

    /// Line `index` without its line break.
    fn line(&self, index: usize) -> String;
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
    pub(crate) fn load(path: &Path) -> io::Result<Self> {
        Ok(Self { rope: Rope::from_str(&std::fs::read_to_string(path)?) })
    }
}

impl TextSource for Whole {
    fn len_bytes(&self) -> usize {
        self.text.len()
    }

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
}

impl TextSource for Roped {
    fn len_bytes(&self) -> usize {
        self.rope.len_bytes()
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
            assert_eq!(source.len_bytes(), "first\r\nsecond\n\n第四行\nlast".len());
            assert_eq!(source.line_count(), 5);
            assert_eq!(source.line(0), "first");
            assert_eq!(source.line(1), "second");
            assert_eq!(source.line(2), "");
            assert_eq!(source.line(3), "第四行");
            assert_eq!(source.line(4), "last");
        }
    }
}
