//! Where each named element of an SVG lives in the file's bytes.
//!
//! An SVG page draws a picture, and a picture has no text; the column beside it shows the bytes,
//! so something has to say which bytes drew the shape the reader is looking at. Only an element
//! with an `id` can be named in both worlds, so only those are recorded: an unnamed shape is not
//! guessed at, which keeps the band from pointing at the wrong line.

use std::ops::Range;

/// One element that carries an `id`, and the bytes it occupies, its own tags included.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Element {
    pub(crate) id: String,
    pub(crate) span: Range<usize>,
}

/// Every element of `text` that carries an `id`, in the order they are opened.
pub(crate) fn elements(text: &str) -> Vec<Element> {
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    // Open elements, so a closing tag can give its element the whole bytes it spans.
    let mut open: Vec<(String, Option<String>, usize)> = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] != b'<' {
            at += 1;
            continue;
        }
        if bytes[at..].starts_with(b"<!--") {
            at = skip_to(bytes, at + 4, b"-->");
            continue;
        }
        if bytes[at..].starts_with(b"<![CDATA[") {
            at = skip_to(bytes, at + 9, b"]]>");
            continue;
        }
        if bytes[at..].starts_with(b"<?") {
            at = skip_to(bytes, at + 2, b"?>");
            continue;
        }
        if bytes[at..].starts_with(b"<!") {
            at = skip_to(bytes, at + 2, b">");
            continue;
        }
        let closing = bytes.get(at + 1) == Some(&b'/');
        let name_at = at + if closing { 2 } else { 1 };
        let Some(name) = tag_name(bytes, name_at) else {
            at += 1;
            continue;
        };
        let Some(end) = tag_end(bytes, name_at + name.len()) else {
            break;
        };
        // A tag closes itself when the last thing before its `>` is a `/`.
        let self_closing = end > 0 && bytes.get(end - 1) == Some(&b'/');
        if closing {
            // The nearest open element of this name owns the bytes up to here.
            if let Some(index) = open.iter().rposition(|(open_name, _, _)| *open_name == name) {
                let (_, id, start) = open.remove(index);
                if let Some(id) = id {
                    found.push(Element { id, span: start..end + 1 });
                }
            }
            at = end + 1;
            continue;
        }
        let id = attribute(bytes, name_at + name.len(), b"id");
        if self_closing {
            if let Some(id) = id
                && !id.is_empty()
            {
                found.push(Element { id, span: at..end + 1 });
            }
            at = end + 1;
            continue;
        }
        open.push((name, id.filter(|id| !id.is_empty()), at));
        at = end + 1;
    }
    // An element that never closes keeps only its opening tag: that is still where it starts.
    for (_, id, start) in open {
        if let Some(id) = id {
            found.push(Element { id, span: start..bytes.len() });
        }
    }
    found
}

/// The line `offset` falls on, counted from the top.
pub(crate) fn line_of(text: &str, offset: usize) -> usize {
    let end = offset.min(text.len());
    text.get(..end).map_or(0, |head| head.matches('\n').count())
}

fn skip_to(bytes: &[u8], from: usize, needle: &[u8]) -> usize {
    let mut at = from;
    while at + needle.len() <= bytes.len() {
        if &bytes[at..at + needle.len()] == needle {
            return at + needle.len();
        }
        at += 1;
    }
    bytes.len()
}

fn tag_name(bytes: &[u8], from: usize) -> Option<String> {
    let mut end = from;
    while end < bytes.len() {
        let byte = bytes[end];
        let known = byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b':' | b'.');
        if !known {
            break;
        }
        end += 1;
    }
    (end > from).then(|| String::from_utf8_lossy(&bytes[from..end]).into_owned())
}

/// Where the tag that started at `from` ends: the index of its closing `>`.
fn tag_end(bytes: &[u8], from: usize) -> Option<usize> {
    let mut at = from;
    let mut quote: Option<u8> = None;
    while at < bytes.len() {
        let byte = bytes[at];
        match quote {
            Some(open) => {
                if byte == open {
                    quote = None;
                }
            }
            None => match byte {
                b'"' | b'\'' => quote = Some(byte),
                b'<' => return None,
                b'>' => return Some(at),
                _ => {}
            },
        }
        at += 1;
    }
    None
}

/// The value of attribute `wanted` in the tag whose name ends at `from`.
fn attribute(bytes: &[u8], from: usize, wanted: &[u8]) -> Option<String> {
    let end = tag_end(bytes, from)?;
    let mut at = from;
    while at < end {
        // Skip air and stray slashes.
        while at < end && (bytes[at].is_ascii_whitespace() || bytes[at] == b'/') {
            at += 1;
        }
        let name_start = at;
        while at < end
            && (bytes[at].is_ascii_alphanumeric() || matches!(bytes[at], b'-' | b'_' | b':'))
        {
            at += 1;
        }
        if at == name_start {
            at += 1;
            continue;
        }
        let name = &bytes[name_start..at];
        while at < end && bytes[at].is_ascii_whitespace() {
            at += 1;
        }
        if bytes.get(at) != Some(&b'=') {
            continue;
        }
        at += 1;
        while at < end && bytes[at].is_ascii_whitespace() {
            at += 1;
        }
        let Some(&quote) = bytes.get(at) else { break };
        if quote != b'"' && quote != b'\'' {
            continue;
        }
        let value_start = at + 1;
        let mut value_end = value_start;
        while value_end < end && bytes[value_end] != quote {
            value_end += 1;
        }
        if name == wanted {
            return Some(String::from_utf8_lossy(&bytes[value_start..value_end]).into_owned());
        }
        at = value_end + 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(svg: &str) -> String {
        crate::encoding::normalise_endings(svg.to_owned())
    }

    #[test]
    fn a_named_shape_is_the_bytes_that_drew_it() {
        let svg = text("<svg><rect id=\"box\" width=\"4\"/></svg>");
        let found = elements(&svg);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, "box");
        assert_eq!(&svg[found[0].span.clone()], "<rect id=\"box\" width=\"4\"/>");
    }

    #[test]
    fn a_named_group_holds_everything_inside_it() {
        let svg = text("<svg>\n<g id=\"layer\">\n<rect/>\n</g>\n</svg>");
        let found = elements(&svg);
        assert_eq!(found.len(), 1);
        assert!(svg[found[0].span.clone()].starts_with("<g id=\"layer\">"));
        assert!(svg[found[0].span.clone()].trim_end().ends_with("</g>"));
    }

    #[test]
    fn a_shape_without_a_name_is_not_guessed_at() {
        let svg = text("<svg><rect width=\"4\"/><circle id=\"dot\"/></svg>");
        let found = elements(&svg);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, "dot");
    }

    #[test]
    fn a_tag_with_air_and_single_quotes_still_names_itself() {
        let svg = text("<svg>\n  <path\n     d=\"M 0 0\"\n     id='trace'/>\n</svg>");
        let found = elements(&svg);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, "trace");
    }

    #[test]
    fn a_comment_is_not_an_element() {
        let svg = text("<svg><!-- <rect id=\"ghost\"/> --><rect id=\"real\"/></svg>");
        let found = elements(&svg);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, "real");
    }

    #[test]
    fn an_element_that_never_closes_still_starts_where_it_starts() {
        let svg = text("<svg>\n<g id=\"cut\">\n<rect/>");
        let found = elements(&svg);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, "cut");
        assert_eq!(line_of(&svg, found[0].span.start), 1);
    }

    #[test]
    fn the_line_an_element_starts_on_is_counted_from_the_top() {
        let svg = text("<svg>\n<a id=\"one\"/>\n\n<b id=\"two\"/>\n</svg>");
        let found = elements(&svg);
        let two = found.iter().find(|element| element.id == "two").expect("two");
        assert_eq!(line_of(&svg, two.span.start), 3);
    }
}
