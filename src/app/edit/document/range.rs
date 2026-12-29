//! A byte range with an anchor and a head: a selection or a cursor in an editable document.
//!
//! The helix translator was the first user of this shape (`helix-core/src/selection.rs` and
//! `movement.rs`), but ordinary multi-cursor editing and language-driven renames use it too, so it
//! lives beside the document model instead of inside one configuration.

use super::doc::Doc;

/// One selection. `anchor` is where it started, `head` where it ends; equal means a cursor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Range {
    pub(crate) anchor: usize,
    pub(crate) head: usize,
    /// The column a run of `j`/`k` aims at, kept across short lines (hx: `old_visual_position`).
    pub(crate) goal: Option<(usize, usize)>,
    /// `x` marks whole lines, so `d` takes the newline as well (hx's `linewise`).
    pub(crate) linewise: bool,
}

impl Range {
    pub(crate) const fn point(at: usize) -> Self {
        Self { anchor: at, head: at, goal: None, linewise: false }
    }

    pub(crate) const fn new(anchor: usize, head: usize) -> Self {
        Self { anchor, head, goal: None, linewise: false }
    }

    pub(crate) const fn is_empty(self) -> bool {
        self.anchor == self.head
    }

    pub(crate) fn from(&self) -> usize {
        self.anchor.min(self.head)
    }

    pub(crate) fn to(&self) -> usize {
        self.anchor.max(self.head)
    }

    /// The character the range sits on: the last one selected, or the head when empty.
    pub(crate) fn cursor(&self, doc: &Doc) -> usize {
        if self.head > self.anchor { doc.prev_char(self.head) } else { self.head }
    }

    /// What the editor paints and `d` deletes: an empty range still covers one character.
    pub(crate) fn min_width_1(&self, doc: &Doc) -> (usize, usize) {
        if self.is_empty() {
            (self.head, doc.next_char(self.head))
        } else {
            (self.from(), self.to())
        }
    }
}
