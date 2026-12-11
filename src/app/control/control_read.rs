//! Reading a line range out of the active tab, for a remote caller.
//!
//! The window could already be told to open, go to and search a file, but not to hand its text
//! back — which is the first thing an agent asks for. This reads whichever body the tab has (the
//! model, or the mapping a read-only tab keeps), so a 150 MB file is readable without loading it.

use crate::app::doc::Doc;

/// How many lines one answer carries. A caller asking for a whole 40 MB file gets a slice and a
/// note rather than megabytes through a pipe.
const MAX_LINES: usize = 4_000;

impl crate::App {
    /// `read [from] [to]`: lines of the active tab, 1-based and inclusive.
    pub(crate) fn read_lines(&self, from: Option<usize>, to: Option<usize>) -> String {
        let Some(state) = self.state.get(self.active) else {
            return "error: no open tab\n".to_owned();
        };
        // A binary tab holds no text by design, so an empty answer would read as "the file is
        // empty". The caller is told what the tab is instead.
        if state.file.binary == Some(true) {
            return "error: this tab is a binary file and has no readable text\n".to_owned();
        }
        let mapped;
        let doc = match state.edit.editor.as_ref() {
            Some(doc) => doc,
            None => match state.file.mapped.as_ref() {
                Some(mapped_body) => {
                    mapped = Doc::from_mapped(std::sync::Arc::clone(mapped_body));
                    &mapped
                }
                None => return "error: this tab has no readable text yet\n".to_owned(),
            },
        };
        lines_of(doc, from, to)
    }
}

/// The text of a range, clamped to the document and to [`MAX_LINES`].
pub(crate) fn lines_of(doc: &Doc, from: Option<usize>, to: Option<usize>) -> String {
    // A file that ends with a newline has one more row than it has lines, and that row is empty:
    // handing it back would be one blank line a reader never wrote. So the count skips it.
    let total = doc.line_count().max(1);
    let rows = if total > 1 && doc.line_text(total - 1).is_empty() { total - 1 } else { total };
    let first = (from.unwrap_or(1)).max(1) - 1;
    if first >= rows {
        return format!("error: no line {} (the file has {rows} lines)\n", first + 1);
    }
    let last = to.unwrap_or(rows).max(first + 1).min(rows);
    let capped = (last - first).min(MAX_LINES);
    let end = first + capped;
    let mut out = String::new();
    for row in first..end {
        out.push_str(&doc.line_text(row));
        out.push('\n');
    }
    if end < last || end < rows && to.is_none() {
        // Say what was left out, in a shape a caller can spot: it starts a line with `[`.
        out.push_str(&format!("[truncated: only lines {}–{} of {rows}]\n", first + 1, end));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::lines_of;

    fn doc(text: &str) -> crate::app::doc::Doc {
        crate::app::doc::Doc::new(text.to_owned())
    }

    #[test]
    fn a_range_says_exactly_those_lines() {
        let text = "one\ntwo\nthree\nfour\n";
        assert_eq!(lines_of(&doc(text), Some(2), Some(3)), "two\nthree\n");
        assert_eq!(lines_of(&doc(text), Some(1), Some(1)), "one\n");
    }

    #[test]
    fn no_range_is_the_whole_file() {
        assert_eq!(lines_of(&doc("a\nb\n"), None, None), "a\nb\n");
    }

    #[test]
    fn a_range_past_the_end_is_clamped_rather_than_refused() {
        assert_eq!(lines_of(&doc("a\nb\n"), Some(2), Some(99)), "b\n");
        let missing = lines_of(&doc("a\nb\n"), Some(9), None);
        assert!(missing.starts_with("error: no line 9"), "{missing:?}");
    }

    #[test]
    fn a_long_file_is_cut_short_and_says_so() {
        let text: String = (1..=5_000).map(|n| format!("line {n}\n")).collect();
        let answer = lines_of(&doc(&text), None, None);
        assert_eq!(answer.lines().count(), 4_001, "the slice plus its note");
        assert!(answer.contains("[truncated: only lines 1–4000 of 5000]"), "{answer:?}");
    }
}
