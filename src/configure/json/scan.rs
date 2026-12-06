//! Where each value of a JSON text begins and ends, keyed by the path the tree draws.
//!
//! The tree walks the parsed value and names every node with a path (`$.a`, `$[0]`). This scan
//! rebuilds the same paths straight from the bytes, so a node on screen can name the line it is
//! written on — the tree itself has no idea where in the text it came from.
//!
//! Keys written with escapes are left as they were written, so such a key matches the raw text
//! rather than the decoded name; a tree node for it simply finds no line and says nothing.

use std::ops::Range;

/// Every value in `text`, with the byte range it occupies, deepest first in document order.
pub(crate) fn ranges(text: &str) -> Vec<(String, Range<usize>)> {
    let mut scan = Scan { bytes: text.as_bytes(), at: 0, found: Vec::new() };
    scan.skip();
    scan.value("$");
    scan.found
}

struct Scan<'a> {
    bytes: &'a [u8],
    at: usize,
    found: Vec<(String, Range<usize>)>,
}

impl<'a> Scan<'a> {
    fn skip(&mut self) {
        while matches!(self.bytes.get(self.at), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.at += 1;
        }
    }

    /// The bytes between the quotes, escapes left as they were written.
    fn string(&mut self) -> Option<&'a str> {
        if self.bytes.get(self.at) != Some(&b'"') {
            return None;
        }
        let start = self.at + 1;
        let mut at = start;
        while let Some(byte) = self.bytes.get(at) {
            match byte {
                b'\\' => at += 2,
                b'"' => {
                    self.at = at + 1;
                    return std::str::from_utf8(&self.bytes[start..at]).ok();
                }
                _ => at += 1,
            }
        }
        None
    }

    /// One value at the cursor, recorded under `path` and left after its last byte.
    fn value(&mut self, path: &str) {
        self.skip();
        let start = self.at;
        match self.bytes.get(self.at) {
            Some(b'{') => {
                self.at += 1;
                loop {
                    self.skip();
                    match self.bytes.get(self.at) {
                        Some(b'}') => {
                            self.at += 1;
                            break;
                        }
                        Some(b',') => self.at += 1,
                        Some(b'"') => {
                            let Some(key) = self.string() else { break };
                            self.skip();
                            if self.bytes.get(self.at) == Some(&b':') {
                                self.at += 1;
                            }
                            self.value(&format!("{path}.{key}"));
                        }
                        _ => break,
                    }
                }
            }
            Some(b'[') => {
                self.at += 1;
                let mut index = 0;
                loop {
                    self.skip();
                    match self.bytes.get(self.at) {
                        Some(b']') => {
                            self.at += 1;
                            break;
                        }
                        Some(b',') => self.at += 1,
                        None => break,
                        _ => {
                            self.value(&format!("{path}[{index}]"));
                            index += 1;
                        }
                    }
                }
            }
            Some(b'"') => {
                self.string();
            }
            Some(_) => {
                // A number or a literal: it runs until whatever ends a value ends it.
                while let Some(byte) = self.bytes.get(self.at) {
                    if matches!(byte, b',' | b'}' | b']' | b' ' | b'\n' | b'\r' | b'\t') {
                        break;
                    }
                    self.at += 1;
                }
            }
            None => {}
        }
        self.found.push((path.to_owned(), start..self.at));
    }
}

/// Which line of `text` the byte at `offset` is on, counted from zero.
pub(crate) fn line_of(text: &str, offset: usize) -> usize {
    let end = offset.min(text.len());
    text.get(..end).map_or(0, |head| head.matches('\n').count())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(text: &str) -> Vec<String> {
        ranges(text).into_iter().map(|(path, _)| path).collect()
    }

    fn range_of(text: &str, path: &str) -> Option<Range<usize>> {
        ranges(text).into_iter().find(|(found, _)| found == path).map(|(_, range)| range)
    }

    #[test]
    fn every_node_gets_the_path_the_tree_draws_it_under() {
        let text = "{\"a\": 1, \"b\": {\"c\": [1, 2, 3]}}";
        let mut found = paths(text);
        found.sort();
        let mut wanted = vec!["$", "$.a", "$.b", "$.b.c", "$.b.c[0]", "$.b.c[1]", "$.b.c[2]"];
        wanted.sort();
        assert_eq!(found, wanted);
    }

    #[test]
    fn a_value_runs_from_its_first_byte_to_its_last() {
        let text = "{\"a\": [1, 2]}";
        let range = range_of(text, "$.a").expect("the array");
        assert_eq!(&text[range], "[1, 2]");
        let range = range_of(text, "$").expect("the root");
        assert_eq!(&text[range], "{\"a\": [1, 2]}");
    }

    #[test]
    fn a_string_holds_its_escapes_and_the_quotes_around_it_do_not_end_it_early() {
        let text = "{\"a\": \"x\\\"y\"}";
        let range = range_of(text, "$.a").expect("the string");
        assert_eq!(&text[range], "\"x\\\"y\"");
    }

    #[test]
    fn the_line_a_value_starts_on_is_counted_from_the_top() {
        let text = "{\n  \"a\": 1,\n  \"b\": 2\n}";
        let range = range_of(text, "$.b").expect("the second key");
        assert_eq!(line_of(text, range.start), 2);
        assert_eq!(line_of(text, 0), 0);
    }

    #[test]
    fn text_that_is_not_json_still_yields_what_it_could() {
        // A truncated document still says where the root and the key it reached begin.
        // A truncated document still says where the root and the key it reached begin. The
        // nodes finish child-first, so the order is the order they closed in, not the source's.
        let mut found = paths("{\"a\": 1");
        found.sort();
        assert_eq!(found, vec!["$", "$.a"]);
        assert!(ranges("").len() <= 1);
        assert!(ranges("   ").len() <= 1);
    }

    #[test]
    fn a_file_with_windows_endings_is_scanned_after_they_are_rewritten() {
        // The column draws a `Doc`, and a `Doc` rewrites `\r\n` as `\n` on the way in. Scanning
        // the raw bytes would name offsets two places off in the column for every line above the
        // one it points at, so the text is rewritten first — and only then scanned.
        let raw = "{\r\n  \"a\": 1,\r\n  \"b\": 2\r\n}\r\n";
        let rewritten = crate::encoding::normalise_endings(raw.to_owned());
        let range = range_of(&rewritten, "$.b").expect("the second key");
        assert_eq!(&rewritten[range.clone()], "2");
        assert_eq!(line_of(&rewritten, range.start), 2);
        // The raw bytes would put the same key two bytes further along, and still on line 2, so
        // only the rewritten text keeps a byte offset meaning the same place in both.
        let raw_range = range_of(raw, "$.b").expect("the second key");
        assert_eq!(raw_range.start, range.start + 2);
    }
}
