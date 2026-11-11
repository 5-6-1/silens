//! Finding the block a row opens: where it ends, and whether it is worth folding at all.
//!
//! This is deliberately local: a row is a fold candidate when its own braces leave the depth
//! higher than it started, and the end is found by reading forward from that row until the
//! depth returns. No pass over the whole file is needed, so an arrow appears on row 900 000 of
//! a 40 MB file as fast as on row 3.
//!
//! The consequence, stated plainly: blocks are found by brace balance, not by a parser. A
//! block split by a brace that only exists inside a string or a comment would be wrong, which
//! is what the small lexer below is for; a multi-line raw string can still fool it, and the
//! answer there is "the fold is wrong", never "the document was changed".

use std::collections::BTreeMap;

use super::doc::Doc;

/// The furthest a block may reach, in rows and in bytes. A fold that would swallow thousands
/// of lines is not a fold a reader asked for, and the scan has to stay cheap.
const CAP_ROWS: usize = 5_000;
const CAP_BYTES: usize = 512 * 1024;

/// Answers already given, so hovering the gutter does not re-read a block every frame.
const CACHE_MAX: usize = 4_096;

/// The block-end cache of one tab.
#[derive(Default)]
pub(crate) struct Scan {
    known: BTreeMap<usize, Option<usize>>,
}

impl Scan {
    pub(crate) fn clear(&mut self) {
        self.known.clear();
    }

    /// The row after the block that `row` opens, when folding it would hide anything.
    pub(crate) fn end_of(&mut self, doc: &Doc, row: usize) -> Option<usize> {
        if let Some(&answer) = self.known.get(&row) {
            return answer;
        }
        let answer = find_block_end(doc, row);
        if self.known.len() >= CACHE_MAX {
            self.known.clear();
        }
        self.known.insert(row, answer);
        answer
    }

    #[cfg(test)]
    pub(crate) fn cached(&self) -> usize {
        self.known.len()
    }
}

/// Read forward from `row` until the braces it opened are closed again.
fn find_block_end(doc: &Doc, row: usize) -> Option<usize> {
    let mut lex = Lex::default();
    let mut depth = lex.delta(&doc.line_text(row));
    if depth <= 0 {
        return None;
    }
    let mut bytes = 0;
    let last = doc.line_count().min(row.saturating_add(CAP_ROWS + 1));
    for line in row + 1..last {
        let text = doc.line_text(line);
        bytes += text.len() + 1;
        depth += lex.delta(&text);
        if depth <= 0 {
            return Some(line + 1);
        }
        if bytes > CAP_BYTES {
            return None;
        }
    }
    None
}

/// Just enough of a lexer to keep braces in comments and literals out of the count.
#[derive(Clone, Copy, Default)]
struct Lex {
    block_comment: bool,
}

impl Lex {
    /// How much one line changes the brace depth. `{}` and `[]` count; `()` never folds.
    fn delta(&mut self, text: &str) -> i64 {
        let bytes = text.as_bytes();
        let mut delta = 0i64;
        let mut quote: Option<u8> = None;
        let mut i = 0;
        while i < bytes.len() {
            let byte = bytes[i];
            if let Some(closing) = quote {
                if byte == b'\\' {
                    i += 2;
                    continue;
                }
                if byte == closing {
                    quote = None;
                }
                i += 1;
                continue;
            }
            if self.block_comment {
                if byte == b'*' && bytes.get(i + 1) == Some(&b'/') {
                    self.block_comment = false;
                    i += 2;
                    continue;
                }
                i += 1;
                continue;
            }
            match byte {
                b'/' if bytes.get(i + 1) == Some(&b'/') => break,
                b'/' if bytes.get(i + 1) == Some(&b'*') => {
                    self.block_comment = true;
                    i += 2;
                }
                b'"' | b'`' => {
                    quote = Some(byte);
                    i += 1;
                }
                // An apostrophe is a character literal only when one closes it: `'a'`, `'\n'`.
                // Otherwise it is the apostrophe of prose in a comment, or a lifetime.
                b'\'' if ends_a_literal(bytes, i) => {
                    quote = Some(b'\'');
                    i += 1;
                }
                b'{' | b'[' => {
                    delta += 1;
                    i += 1;
                }
                b'}' | b']' => {
                    delta -= 1;
                    i += 1;
                }
                _ => i += 1,
            }
        }
        delta
    }
}

/// Whether the quote at `at` opens a character literal that closes within three bytes.
fn ends_a_literal(bytes: &[u8], at: usize) -> bool {
    match bytes.get(at + 1) {
        Some(b'\\') => bytes.get(at + 3) == Some(&b'\''),
        Some(_) => bytes.get(at + 2) == Some(&b'\''),
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(text: &str) -> Doc {
        Doc::new(text.to_owned())
    }

    #[test]
    fn a_rust_function_folds_to_its_closing_brace() {
        let text = "fn a() {\n    let x = 1;\n    let y = 2;\n}\n\nfn b() {}\n";
        let mut scan = Scan::default();
        // Rows: 0 fn a, 1..2 body, 3 `}`. Folding hides rows 1..=3, so the next row is 4.
        assert_eq!(scan.end_of(&doc(text), 0), Some(4));
        assert_eq!(scan.end_of(&doc(text), 4), None, "a blank row opens nothing");
        assert_eq!(scan.end_of(&doc(text), 5), None, "one line hides nothing");
    }

    #[test]
    fn braces_inside_a_string_do_not_count() {
        let text = "fn a() {\n    let s = \"}\";\n    let t = '{';\n}\n";
        let mut scan = Scan::default();
        assert_eq!(scan.end_of(&doc(text), 0), Some(4));
    }

    #[test]
    fn braces_inside_comments_do_not_count() {
        let text = "fn a() {\n    // a closing brace: }\n    /* } } */\n    let x = 1;\n}\n";
        let mut scan = Scan::default();
        assert_eq!(scan.end_of(&doc(text), 0), Some(5));
    }

    #[test]
    fn nested_blocks_each_report_their_own_end() {
        let text = "impl A {\n    fn a() {\n        let x = 1;\n    }\n}\n";
        let mut scan = Scan::default();
        assert_eq!(scan.end_of(&doc(text), 0), Some(5), "the impl closes last");
        assert_eq!(scan.end_of(&doc(text), 1), Some(4), "the method closes first");
    }

    #[test]
    fn a_line_that_closes_more_than_it_opens_is_not_a_header() {
        let text = "}\n}\n";
        let mut scan = Scan::default();
        assert_eq!(scan.end_of(&doc(text), 0), None);
        assert_eq!(scan.end_of(&doc(text), 1), None);
    }

    #[test]
    fn an_unclosed_block_offers_nothing() {
        let text = "fn a() {\n    let x = 1;\n";
        let mut scan = Scan::default();
        assert_eq!(scan.end_of(&doc(text), 0), None);
    }

    #[test]
    fn a_json_object_folds_and_a_brace_in_a_key_does_not() {
        let text = "{\n  \"a}\": 1,\n  \"b\": [\n    2\n  ]\n}\n";
        let mut scan = Scan::default();
        assert_eq!(scan.end_of(&doc(text), 0), Some(6));
        assert_eq!(scan.end_of(&doc(text), 2), Some(5), "the array folds too");
    }

    #[test]
    fn an_apostrophe_in_prose_does_not_open_a_literal() {
        let text = "fn a() {\n    // don't fold this\n    let x = 1;\n}\n";
        let mut scan = Scan::default();
        assert_eq!(scan.end_of(&doc(text), 0), Some(4));
    }

    #[test]
    fn the_answer_is_cached_and_the_cache_can_be_dropped() {
        let text = "fn a() {\n    let x = 1;\n}\n";
        let mut scan = Scan::default();
        assert_eq!(scan.end_of(&doc(text), 0), Some(3));
        assert_eq!(scan.cached(), 1);
        assert_eq!(scan.end_of(&doc(text), 0), Some(3));
        assert_eq!(scan.cached(), 1, "a second look is free");
        scan.clear();
        assert_eq!(scan.cached(), 0);
        assert_eq!(scan.end_of(&doc(text), 0), Some(3), "an edit asks again");
    }
}
