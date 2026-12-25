//! Constructs the page has no shape for, drawn as the source wrote them.
//!
//! A wiki link, inline maths, a footnote's label, YAML front matter: the parser reports them, but
//! this page has no furniture for them, and dropping the events hid part of the file — the one
//! promise a rendered page must not break. So the bytes go on the page verbatim, in the plain
//! face, with their own ranges: still selectable, still editable, just not prettified.

use std::ops::Range;

use super::{Block, Run, Style};

/// Draw `range` literally in the innermost open block, and answer the byte the page has now
/// drawn up to, so the events inside it are not drawn a second time.
pub(super) fn literal(blocks: &mut [Block], text: &str, range: Range<usize>) -> usize {
    let Some(block) = blocks.last_mut() else {
        return range.start;
    };
    if range.start < range.end && range.end <= text.len() {
        block.runs.push(Run {
            source: range.clone(),
            text: text[range.clone()].to_owned(),
            style: Style::Plain,
            url: None,
            picture: None,
        });
    }
    range.end
}

/// `[^1]: ` — the label a footnote definition opens with. No run covers it, so a definition used to
/// arrive as a bare paragraph with its marker gone.
pub(super) fn footnote_prefix(text: &str, range: Range<usize>) -> Range<usize> {
    let slice = &text[range.clone()];
    let Some(at) = slice.find("]:") else {
        return range.start..range.start;
    };
    let mut end = range.start + at + 2;
    let rest = &text[end..range.end];
    end += rest.len() - rest.trim_start().len();
    range.start..end
}

/// `: ` — the marker a definition list puts in front of its definition.
pub(super) fn definition_prefix(text: &str, range: Range<usize>) -> Range<usize> {
    let slice = &text[range.clone()];
    if !slice.starts_with(':') {
        return range.start..range.start;
    }
    let mut end = range.start + 1;
    for (at, ch) in slice.char_indices().skip(1) {
        if ch == ' ' || ch == '\t' {
            end = range.start + at + ch.len_utf8();
        } else {
            break;
        }
    }
    range.start..end
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blocks(text: &str) -> Vec<Block> {
        super::super::blocks(text)
    }

    fn drawn(text: &str) -> String {
        blocks(text).iter().map(|block| block.text()).collect::<Vec<_>>().join("\n")
    }

    #[test]
    fn inline_maths_is_drawn_as_it_was_written() {
        // The formula used to vanish, and a vanished formula cannot be clicked, so the reader
        // could not even see the file had one.
        let page = drawn("Inline $x^2$ maths here.\n");
        assert!(page.contains("$x^2$"), "{page}");
    }

    #[test]
    fn a_footnote_keeps_its_label_and_its_note() {
        let page = drawn("A note here[^1].\n\n[^1]: the note\n");
        assert!(page.contains("[^1]"), "the reference: {page}");
        assert!(page.contains("[^1]: the note"), "the definition: {page}");
    }

    #[test]
    fn a_definition_list_is_drawn_rather_than_dropped() {
        let page = drawn("Term\n: Definition\n");
        assert!(page.contains("Term"), "{page}");
        assert!(page.contains(": Definition"), "{page}");
    }

    #[test]
    fn front_matter_is_shown_as_the_text_it_is() {
        let page = drawn("---\ntitle: hi\n---\n\nbody\n");
        assert!(page.contains("title: hi"), "{page}");
        assert!(page.contains("body"), "{page}");
    }

    #[test]
    fn a_wiki_link_is_drawn_with_its_brackets() {
        let page = drawn("A [[wikilink]] here.\n");
        assert!(page.contains("[[wikilink]]"), "{page}");
    }

    #[test]
    fn raw_html_is_drawn_rather_than_swallowed() {
        let page = drawn("<div>raw</div>\n\npara\n");
        assert!(page.contains("<div>raw</div>"), "{page}");
        assert!(page.contains("para"), "{page}");
    }

    #[test]
    fn straight_quotes_are_not_curled() {
        // Smart punctuation rewrote the characters on the page, so the page showed something the
        // file did not hold. Off, the reader sees the bytes that are there.
        let page = drawn("He said \"hi\" -- and it's fine.\n");
        assert!(page.contains("\"hi\""), "{page}");
        assert!(page.contains("--"), "{page}");
        assert!(!page.contains('“'), "{page}");
    }

    #[test]
    fn a_plain_paragraph_is_unchanged() {
        let page = drawn("Just words, no markers.\n");
        assert_eq!(page, "Just words, no markers.");
    }
}
