//! Where things are on the page: what a find matched, and how far down each heading sits.
//!
//! The outline highlights a chapter and scrolls to one, and the find bar marks and steps through
//! matches. Both are questions about the page this module's caller draws, and both need the same two
//! facts about it: the bytes of the file a thing is, and the points below the page top it landed at.

use crate::configure::markdown::{find, flow, map};
use crate::configure::markdown_outline::Heading;
use std::ops::Range;

/// What the page knows about finding and chapter marks, frame to frame.
#[derive(Default)]
pub(crate) struct Navigation {
    /// The bytes the last find covers, and which of them the reader is standing on.
    hits: Vec<Range<usize>>,
    hit_at: usize,
    /// How far each heading sits below the top of the page, in the order the document lists them.
    outline_ys: Vec<f32>,
    /// The query the hits above were found for, so a new search can start at its first match.
    query: String,
    /// Where the page's content started, and how far it was scrolled, on the last frame: together
    /// with a run's screen rectangle they say how far down the page that run lives.
    origin: Option<egui::Pos2>,
    scrolled: f32,
}

impl Navigation {
    /// Where the reader asked to be taken this frame, in page points.
    ///
    /// Three things ask, and they all answer in the one currency the scrolling area takes: a fresh
    /// search lands on its first match, Enter / Shift+Enter in the find card steps the visible
    /// match, and a heading picked from the outline goes to that heading. Each asks with its own
    /// words — a query, a nonce, a heading id — and all of them are read here, on purpose: one
    /// place decides where the page is taken, so two of them can never disagree about it.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn wanted(
        &mut self, source: &str, query: &str, advance: (u64, i32), last_nonce: &mut u64,
        jump: Option<&str>, outline: &[Heading], drawn: &[flow::Drawn],
    ) -> Option<f32> {
        let mut wanted = match self.search(source, query) {
            true => self.match_offset(drawn),
            false => None,
        };
        let (nonce, delta) = advance;
        if nonce != *last_nonce {
            *last_nonce = nonce;
            if delta != 0 {
                self.advance(delta);
            }
            if self.found() {
                wanted = self.match_offset(drawn);
            }
        }
        if let Some(y) = jump.and_then(|id| {
            outline
                .iter()
                .position(|heading| heading.id == id)
                .and_then(|index| self.heading(index))
        }) {
            wanted = Some(y);
        }
        wanted
    }

    /// Look for `query` in the bytes the page was laid out from, keeping the reader on their match.
    ///
    /// Answers whether this is a new search: the reader who just typed a query wants to be shown
    /// its first match, not to stay where the last one left them.
    pub(crate) fn search(&mut self, source: &str, query: &str) -> bool {
        let fresh = self.query != query;
        if fresh {
            self.query = query.to_owned();
            self.hit_at = 0;
        }
        self.hits = find::hits(source, query);
        if self.hit_at >= self.hits.len() {
            self.hit_at = 0;
        }
        fresh && !self.hits.is_empty()
    }

    /// Whether this search has anything to step through.
    pub(crate) fn found(&self) -> bool {
        !self.hits.is_empty()
    }

    /// Step `delta` matches, wrapping: Enter in the find bar walks the page round.
    pub(crate) fn advance(&mut self, delta: i32) {
        if self.hits.is_empty() {
            return;
        }
        let count = self.hits.len() as i64;
        self.hit_at = (self.hit_at as i64 + i64::from(delta)).rem_euclid(count) as usize;
    }

    /// The band of every match on the page, and whether it is the one the reader is standing on.
    ///
    /// The bands come from the rectangles the previous frame allocated, the same set the page's own
    /// furniture is drawn from: what is on screen this frame was measured last frame.
    pub(crate) fn bands(&self, drawn: &[flow::Drawn]) -> Vec<(egui::Rect, bool)> {
        self.hits
            .iter()
            .enumerate()
            .filter_map(|(index, hit)| {
                find::band(drawn, hit).map(|rect| (rect, index == self.hit_at))
            })
            .collect()
    }

    /// How far down the page the reader's own match sits, in points from the top of the content.
    pub(crate) fn match_offset(&self, drawn: &[flow::Drawn]) -> Option<f32> {
        let origin = self.origin?;
        let band = find::band(drawn, self.hits.get(self.hit_at)?)?;
        Some((band.top() - origin.y + self.scrolled).max(0.0))
    }

    /// How far down the page the run holding `at` sits, in points from the top of the content.
    ///
    /// The source column asks this: a reader who scrolls the bytes himself wants the page to show
    /// the picture of the line he moved to. The run is the last one to start at or before the byte,
    /// because a line inside a paragraph has no run of its own — its block does.
    pub(crate) fn offset_of_byte(&self, drawn: &[flow::Drawn], at: usize) -> Option<f32> {
        let origin = self.origin?;
        let run = drawn
            .iter()
            .filter(|run| run.run.source.start <= at)
            .max_by_key(|run| run.run.source.start)?;
        Some((run.rect.top() - origin.y + self.scrolled).max(0.0))
    }

    /// Take this frame's layout: how far down the page each heading sits.
    pub(crate) fn record(
        &mut self, blocks: &[map::Block], drawn: &[flow::Drawn], origin: egui::Pos2,
    ) {
        self.outline_ys = heading_ys(blocks, drawn, origin.y);
        self.origin = Some(origin);
    }

    /// Keep how far this frame was scrolled, which is what turns a rectangle into a page offset.
    pub(crate) fn scrolled(&mut self, offset: f32) {
        self.scrolled = offset;
    }

    /// How far down the page the heading at `index` sits.
    pub(crate) fn heading(&self, index: usize) -> Option<f32> {
        self.outline_ys.get(index).copied()
    }

    /// Which heading the reader is under, given how far the page is scrolled.
    pub(crate) fn chapter(&self, scroll: f32) -> Option<usize> {
        crate::configure::markdown_outline::chapter_index(&self.outline_ys, scroll)
    }
}

/// How far each heading sits below the top of the page, in the order the document lists them.
///
/// The outline names a chapter and the page answers in points: the two have to be read off the same
/// layout, or picking a chapter scrolls somewhere only roughly right.
fn heading_ys(blocks: &[map::Block], drawn: &[flow::Drawn], origin_y: f32) -> Vec<f32> {
    blocks
        .iter()
        .enumerate()
        .filter(|(_, block)| matches!(block.kind, map::Kind::Heading(_)))
        .filter_map(|(index, _)| {
            drawn
                .iter()
                .filter(|run| run.block == index)
                .map(|run| run.rect.top())
                .fold(None, |lowest: Option<f32>, top| Some(lowest.map_or(top, |y| y.min(top))))
        })
        .map(|top| top - origin_y)
        .collect()
}

#[cfg(test)]
#[path = "navigation_tests.rs"]
mod tests;
