//! Where each named element of an SVG lives in the file's bytes.
//!
//! An SVG page draws a picture, and a picture has no text; the column beside it shows the bytes,
//! so something has to say which bytes drew the shape the reader is looking at. Only an element
//! with an `id` can be named in both worlds, so only those are recorded: an unnamed shape is not
//! guessed at, which keeps the band from pointing at the wrong line.
//!
//! The bytes are read by the very XML parser the rasteriser is handed (`usvg` re-exports it), so
//! the element the picture knows and the element the column bands can never disagree. A file that
//! does not parse has no picture either, and then there is nothing to point at.

use std::ops::Range;

pub(crate) use super::super::text_lines::line_of;

/// One element that carries an `id`, and the bytes it occupies, its own tags included.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Element {
    pub(crate) id: String,
    pub(crate) span: Range<usize>,
}

/// Every element of `text` that carries an `id`, in the order they are opened.
pub(crate) fn elements(text: &str) -> Vec<Element> {
    let Ok(document) = resvg::usvg::roxmltree::Document::parse(text) else {
        return Vec::new();
    };
    document
        .descendants()
        .filter(|node| node.is_element())
        .filter_map(|node| {
            let id = node.attribute("id")?;
            (!id.is_empty()).then(|| Element { id: id.to_owned(), span: node.range() })
        })
        .collect()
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
    fn a_file_that_does_not_parse_has_nothing_to_point_at() {
        // The rasteriser is handed the same parser, so a half-written file draws nothing; a band
        // into it would be pointing at bytes no shape on screen came from.
        let svg = text("<svg>\n<g id=\"cut\">\n<rect/>");
        assert!(elements(&svg).is_empty());
    }

    #[test]
    fn an_empty_name_is_not_a_name() {
        let svg = text("<svg><rect id=\"\"/><rect id=\"kept\"/></svg>");
        let found = elements(&svg);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, "kept");
    }

    #[test]
    fn every_named_element_is_found_however_deeply_it_nests() {
        let svg = text(
            "<svg>\n<g id=\"outer\">\n<g id=\"inner\">\n<rect id=\"leaf\"/>\n</g>\n</g>\n</svg>",
        );
        let found = elements(&svg);
        let ids: Vec<&str> = found.iter().map(|element| element.id.as_str()).collect();
        assert_eq!(ids, vec!["outer", "inner", "leaf"]);
    }

    #[test]
    fn the_line_an_element_starts_on_is_counted_from_the_top() {
        let svg = text("<svg>\n<a id=\"one\"/>\n\n<b id=\"two\"/>\n</svg>");
        let found = elements(&svg);
        let two = found.iter().find(|element| element.id == "two").expect("two");
        assert_eq!(line_of(&svg, two.span.start), 3);
    }
}
