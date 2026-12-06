//! Which element of an SVG the reader is looking at, and where its bytes are.
//!
//! The picture is rasterised from the file, so the only thing both sides know is an element's
//! `id`. The file is scanned once per raster (the bytes of a named element and the line it starts
//! on never change until the file does), and the tree is walked once too, for the box each named
//! element occupies in the file's own units. Those boxes are laid over the picture every frame,
//! which is how "the shape at the top edge" becomes a line of bytes.

use std::collections::HashMap;
use std::path::Path;

use super::scan::{elements, line_of};

/// Where one named element starts in the file, in bytes and in lines.
struct Named {
    span: std::ops::Range<usize>,
    line: usize,
}

/// The bytes and boxes of every named element, kept with the raster they were read for.
pub(crate) struct Anchors {
    /// A new file, a new zoom or a new DPI means a new raster, and the file is read again.
    key: String,
    named: HashMap<String, Named>,
    /// Each named element's box in the file's own units, in the order the tree visits it.
    boxes: Vec<(String, egui::Rect)>,
}

impl Anchors {
    pub(crate) fn empty() -> Self {
        Self { key: String::new(), named: HashMap::new(), boxes: Vec::new() }
    }

    /// Read the file again when `key` says the picture changed; otherwise keep what was read.
    pub(crate) fn refresh(&mut self, key: &str, path: &Path) {
        if self.key == key {
            return;
        }
        self.key = key.to_owned();
        self.named.clear();
        self.boxes.clear();
        let Ok(text) = std::fs::read_to_string(path) else { return };
        let text = crate::encoding::normalise_endings(text);
        for element in elements(&text) {
            let line = line_of(&text, element.span.start);
            self.named.insert(element.id, Named { span: element.span, line });
        }
        self.boxes = boxes_of(path);
    }

    /// The named element nearest the top edge of what the reader can see of the picture.
    ///
    /// `picture` is where the raster was drawn, `natural` its size in the file's own units, and
    /// `top` the top edge of the viewport the picture is looked at through.
    fn at_top(&self, picture: egui::Rect, natural: egui::Vec2, top: f32) -> Option<(&str, &Named)> {
        if natural.x <= 0.0 || self.boxes.is_empty() {
            return None;
        }
        let scale = picture.width() / natural.x;
        let mut best: Option<(f32, &str)> = None;
        for (id, box_) in &self.boxes {
            let rect = egui::Rect::from_min_size(
                picture.min + egui::vec2(box_.min.x * scale, box_.min.y * scale),
                egui::vec2(box_.width() * scale, box_.height() * scale),
            );
            // A shape that ends above the edge has been read and left behind.
            if rect.bottom() <= top {
                continue;
            }
            if best.is_none_or(|(best, _)| rect.top() < best) {
                best = Some((rect.top(), id.as_str()));
            }
        }
        let (_, id) = best?;
        self.named.get_key_value(id).map(|(id, named)| (id.as_str(), named))
    }
}

/// What the column should do this frame, from what the picture looked like last frame.
#[derive(Default)]
pub(crate) struct Following {
    /// The line this module last forced the column to.
    forced: Option<f32>,
    /// The bytes to band: the element the column is showing, when there is one.
    pub(crate) band: Vec<(usize, usize)>,
}

impl Following {
    /// Work out where the column belongs, given the picture as it was drawn last frame.
    ///
    /// The line to put the column at, or `None` when it is already where it should be — or when
    /// the reader put it somewhere themselves and the picture has not changed its mind since.
    pub(crate) fn update(
        &mut self, anchors: &Anchors, picture: egui::Rect, natural: egui::Vec2, top: f32,
        row_height: f32, placed: f32,
    ) -> Option<f32> {
        let (_, element) = anchors.at_top(picture, natural, top)?;
        let (start, end) = (element.span.start, element.span.end);
        self.band = vec![(start, end)];
        if self.forced.is_some_and(|forced| (placed - forced).abs() > 0.5) {
            // The reader moved the column by hand this frame; leave it where they put it.
            return None;
        }
        let line = element.line as f32 * row_height;
        self.forced = Some(line);
        Some(line)
    }
}

/// The box of every named element, in the file's own units.
fn boxes_of(path: &Path) -> Vec<(String, egui::Rect)> {
    let Ok(bytes) = std::fs::read(path) else { return Vec::new() };
    let mut options = resvg::usvg::Options::default();
    options.fontdb_mut().load_system_fonts();
    let Ok(tree) = resvg::usvg::Tree::from_data(&bytes, &options) else { return Vec::new() };
    let mut out = Vec::new();
    walk(tree.root().children(), &mut out);
    out
}

fn walk(nodes: &[resvg::usvg::Node], out: &mut Vec<(String, egui::Rect)>) {
    for node in nodes {
        if !node.id().is_empty() {
            let box_ = node.abs_bounding_box();
            out.push((
                node.id().to_owned(),
                egui::Rect::from_min_size(
                    egui::pos2(box_.x(), box_.y()),
                    egui::vec2(box_.width(), box_.height()),
                ),
            ));
        }
        if let resvg::usvg::Node::Group(group) = node {
            walk(group.children(), out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two shapes, one above the other, each fifty units tall in a hundred-wide file.
    fn anchors() -> Anchors {
        let mut named = HashMap::new();
        named.insert("top".to_owned(), Named { span: 10..40, line: 1 });
        named.insert("below".to_owned(), Named { span: 50..80, line: 2 });
        Anchors {
            key: "D:/art/two.svg".to_owned(),
            named,
            boxes: vec![
                (
                    "top".to_owned(),
                    egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(100.0, 50.0)),
                ),
                (
                    "below".to_owned(),
                    egui::Rect::from_min_size(egui::pos2(0.0, 50.0), egui::vec2(100.0, 50.0)),
                ),
            ],
        }
    }

    /// The picture drawn at `left`, `width` wide, `height` tall.
    fn picture(left: f32, width: f32, height: f32) -> egui::Rect {
        egui::Rect::from_min_size(egui::pos2(left, 0.0), egui::vec2(width, height))
    }

    #[test]
    fn the_shape_under_the_top_edge_is_the_one_the_reader_is_reading() {
        let anchors = anchors();
        let natural = egui::vec2(100.0, 100.0);
        // Nothing has been scrolled: the first shape is at the edge.
        let (id, _) = anchors.at_top(picture(0.0, 100.0, 100.0), natural, 0.0).expect("a shape");
        assert_eq!(id, "top");
        // Scrolled past the first shape's bottom: the second one is under the edge.
        let (id, _) = anchors.at_top(picture(0.0, 100.0, 100.0), natural, 51.0).expect("a shape");
        assert_eq!(id, "below");
    }

    #[test]
    fn the_boxes_follow_the_picture_wherever_it_is_drawn() {
        let anchors = anchors();
        let natural = egui::vec2(100.0, 100.0);
        // Drawn twice as large at x = 300: the second shape now starts at y = 100.
        let (id, _) =
            anchors.at_top(picture(300.0, 200.0, 200.0), natural, 199.0).expect("a shape");
        assert_eq!(id, "below", "the scale and the left edge are both accounted for");
    }

    #[test]
    fn a_scrolled_shape_puts_the_column_on_its_line_with_its_bytes_banded() {
        let anchors = anchors();
        let natural = egui::vec2(100.0, 100.0);
        let mut following = Following::default();
        let line = following
            .update(&anchors, picture(0.0, 100.0, 100.0), natural, 51.0, 18.0, 0.0)
            .expect("the column has somewhere to go");
        assert!((line - 36.0).abs() < 0.01, "the second shape is on line two: {line}");
        assert_eq!(following.band, vec![(50, 80)]);
    }

    #[test]
    fn a_reader_who_moved_the_column_is_not_pulled_back() {
        let anchors = anchors();
        let natural = egui::vec2(100.0, 100.0);
        let mut following = Following::default();
        following.update(&anchors, picture(0.0, 100.0, 100.0), natural, 51.0, 18.0, 0.0);
        // The column is now at 36; the reader has dragged it somewhere else.
        let moved =
            following.update(&anchors, picture(0.0, 100.0, 100.0), natural, 51.0, 18.0, 200.0);
        assert_eq!(moved, None, "the reader's own place stands");
        // The band still names the shape the reader is looking at.
        assert_eq!(following.band, vec![(50, 80)]);
    }
}
