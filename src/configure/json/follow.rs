//! Which line of the source column belongs to the node at the top of the tree.
//!
//! The column is drawn before the tree, so it is always one frame behind: the node whose bottom
//! edge last crossed the top of the viewport is the one the eye lands on. Naming that node's line
//! is what keeps the two halves of the page talking about the same place.

use super::*;

impl JsonRender {
    /// The node a reader sees at the top of the tree, and where its line is in the column.
    ///
    /// The line is left alone while the reader scrolls the column himself: the tree standing
    /// still must not drag him back to a node he has already left behind.
    pub(crate) fn follow(
        &mut self, text: &str, version: u64, row_height: f32, placed: f32,
    ) -> (Vec<(usize, usize)>, Option<f32>) {
        if self.drawn != version || self.rows.is_empty() {
            self.followed = None;
            return (Vec::new(), None);
        }
        let Some(path) = self
            .rows
            .iter()
            .find(|(_, rect)| rect.bottom() > self.top)
            .map(|(path, _)| path.clone())
        else {
            return (Vec::new(), None);
        };
        if self.spans.as_ref().is_none_or(|(seen, _)| *seen != version) {
            self.spans = Some((version, scan::ranges(text)));
        }
        let Some(span) = self
            .spans
            .as_ref()
            .and_then(|(_, spans)| spans.iter().find(|(name, _)| *name == path))
            .map(|(_, span)| span.clone())
        else {
            return (Vec::new(), None);
        };
        // Only the node's first line is banded: a container's range is its whole subtree, and
        // banding that would light up every line the reader can see.
        let end = text
            .get(span.start..)
            .and_then(|rest| rest.find('\n'))
            .map_or(text.len(), |at| span.start + at);
        let line = scan::line_of(text, span.start) as f32 * row_height;
        // The node under the top edge moves a pixel at a time while the reader scrolls the
        // tree, so the column has to be placed on every frame, not only when the node changes.
        // It is left alone only when the reader put it somewhere else himself.
        let admitted = self.followed.as_deref() == Some(path.as_str())
            && self.forced.is_some_and(|forced| (placed - forced).abs() > 0.5);
        self.followed = Some(path);
        if admitted {
            return (vec![(span.start, end)], None);
        }
        self.forced = Some(line);
        (vec![(span.start, end)], Some(line))
    }
}
