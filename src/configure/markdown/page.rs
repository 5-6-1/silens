//! The page's own cursor: where the reader is inside the file, drawn on the projection.
//!
//! A click on the page is turned into a byte of the file — the same truth the source side keeps —
//! and the caret and its band are painted back onto the runs that cover that byte. Everything here
//! reads `flow::Drawn`, so the day the page draws itself nothing in this file changes.

use std::ops::Range;

use super::flow::Drawn;
use super::select;
use super::{apply, flow, map, typing};

/// The page's cursor: the byte in the file, and what this frame laid out around it.
pub(crate) struct Page {
    pub(crate) cursor: usize,
    selection: Range<usize>,
    drawn: Vec<Drawn>,
    typing: typing::Typing,
    /// The text this page last laid out. Typing does not touch it: the picture keeps the shape the
    /// reader is looking at until something asks for a new projection.
    shown: String,
    asked: bool,
    /// Whether this frame's rectangles were handed over by the drawing pass instead of measured.
    given: bool,
}

impl Page {
    pub(crate) fn new() -> Self {
        Self {
            cursor: 0,
            selection: 0..0,
            drawn: Vec::new(),
            typing: typing::Typing::new(),
            shown: String::new(),
            asked: true,
            given: false,
        }
    }

    /// Hand the page the rectangles this frame drew, so the caret sits on what is on screen.
    pub(crate) fn place(&mut self, drawn: Vec<Drawn>) {
        self.drawn = drawn;
        self.given = true;
    }

    /// The rectangles the previous drawing pass allocated, for furniture that must sit below text.
    pub(crate) fn rects(&self) -> &[Drawn] {
        &self.drawn
    }

    /// Ask the next frame to project the file again, which is what a command or a refresh does.
    pub(crate) fn refresh(&mut self) {
        self.asked = true;
        self.selection = self.cursor..self.cursor;
    }

    /// Whether the picture in front of the reader is older than the file.
    pub(crate) fn stale(&self, source: &str) -> bool {
        self.shown != source
    }

    /// Whether the invisible field holds the keyboard, i.e. the reader is still typing here.
    pub(crate) fn focused(&self) -> bool {
        self.typing.focused
    }

    /// Leaving the page projects the file again; typing alone never reshapes the picture.
    pub(crate) fn settle(&mut self, source: &str) {
        if self.stale(source) && !self.focused() {
            self.refresh();
        }
    }

    /// What the page has to admit while the picture is older than the file.
    pub(crate) fn marker(&self, source: &str) -> Option<&'static str> {
        (self.stale(source) && self.focused()).then_some("未刷新")
    }

    /// Point, type and paint: the whole per-frame life of the page's cursor.
    ///
    /// Returns whether the file changed. A click puts the cursor on the byte it landed on and
    /// hands the focus to the invisible field; keys then edit that byte of the source, so the
    /// page never holds a copy of the text.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn frame(
        &mut self, ui: &mut egui::Ui, source: &str, column: f32, family: egui::FontFamily,
        origin: egui::Pos2, palette: &crate::theme::Palette, body: f32,
    ) -> Option<crate::configure::Command> {
        if self.asked || self.shown.is_empty() {
            self.shown = source.to_owned();
            self.asked = false;
        }
        let shown = self.shown.clone();
        let laid = map::blocks(&shown);
        // The page was already drawn by whoever had a `Ui` in hand; only a page that was not
        // placed has to measure itself here.
        if std::mem::take(&mut self.given) {
            // keep the rectangles the frame was drawn with
        } else {
            self.drawn = flow::drawn(ui.ctx(), &laid, column, family, origin, body);
        }
        if ui.input(|input| input.pointer.primary_clicked())
            && let Some(point) = ui.input(|input| input.pointer.interact_pos())
            && let Some(at) = offset_at(&shown, &self.drawn, point)
        {
            self.cursor = at;
            self.selection = picture_at(&self.drawn, point).unwrap_or(at..at);
            self.typing.focus();
        }
        let action = self.typing.frame(ui);
        let current = selection_is_current(source, &shown, &self.selection);
        let command = current
            .then(|| apply::command_in(source, &mut self.cursor, action, self.selection.clone()))
            .flatten();
        if command.is_some() || !current {
            self.selection = self.cursor..self.cursor;
        }
        paint(ui.painter(), &self.drawn, &shown, self.selection.clone(), palette);
        if let Some(note) = self.marker(source) {
            // The reader has to know the picture is behind the file while typing continues.
            let at = ui.max_rect().right_top() + egui::vec2(-4.0, 4.0);
            ui.painter().text(
                at,
                egui::Align2::RIGHT_TOP,
                note,
                egui::FontId::proportional(11.0),
                palette.text3,
            );
        }
        command
    }
}

/// The byte range of the file the page currently shows as selected.
pub(crate) type Selection = Range<usize>;

/// The file offset under a point of the page, if that point is over text.
pub(crate) fn offset_at(source: &str, drawn: &[Drawn], point: egui::Pos2) -> Option<usize> {
    let hit = hit_at(drawn, point)?;
    select::byte_of_char(source, &hit.run, hit.char_at(point))
}

fn hit_at(drawn: &[Drawn], point: egui::Pos2) -> Option<&Drawn> {
    drawn.iter().filter(|run| run.rect.contains(point)).min_by(|left, right| {
        let left = left.rect.width() * left.rect.height();
        let right = right.rect.width() * right.rect.height();
        left.total_cmp(&right)
    })
}

/// A painted image has no character cells: clicking it selects its entire Markdown construct.
fn picture_at(drawn: &[Drawn], point: egui::Pos2) -> Option<Range<usize>> {
    let hit = hit_at(drawn, point)?;
    hit.galley.is_none().then(|| hit.run.picture.clone()).flatten()
}

/// A range captured from an older frame must still denote the same source text.
fn selection_is_current(source: &str, shown: &str, selection: &Range<usize>) -> bool {
    selection.is_empty()
        || matches!(
            (source.get(selection.clone()), shown.get(selection.clone())),
            (Some(current), Some(painted)) if current == painted
        )
}

/// The rectangles a selection covers, one per line of the runs it touches.
pub(crate) fn bands(drawn: &[Drawn], source: &str, selection: Selection) -> Vec<egui::Rect> {
    let mut rects = Vec::new();
    for run in drawn {
        let covered = select::visible(source, selection.clone(), std::slice::from_ref(&run.run));
        let Some(chars) = covered.into_iter().next() else { continue };
        rects.extend(between(run, chars));
    }
    rects
}

/// The caret's rectangle at a byte of the file, as tall as the run it sits in.
pub(crate) fn caret(drawn: &[Drawn], source: &str, at: usize) -> Option<egui::Rect> {
    let run = drawn
        .iter()
        .find(|run| run.run.source.start <= at && at <= run.run.source.end)
        .or_else(|| drawn.iter().find(|run| run.run.source.start >= at))?;
    let index =
        select::visible(source, at..at.max(run.run.source.start), std::slice::from_ref(&run.run));
    let index = if index.is_empty() { char_of_byte(source, run, at) } else { index[0].start };
    let height = run.rect.height().max(1.0);
    let x = column(run, index).map_or(run.rect.min.x, |x| run.rect.min.x + x);
    Some(egui::Rect::from_min_size(egui::pos2(x, run.rect.min.y), egui::vec2(1.5, height)))
}

/// Which character of a run a file byte sits at.
fn char_of_byte(source: &str, run: &Drawn, at: usize) -> usize {
    let Some(text) = source.get(run.run.source.clone()) else { return 0 };
    let bytes = at.saturating_sub(run.run.source.start).min(text.len());
    text.get(..bytes).map_or(0, |seen| seen.chars().count())
}

/// The x a character starts at inside its run, from the run's own layout.
fn column(run: &Drawn, index: usize) -> Option<f32> {
    let galley = run.galley.as_ref()?;
    Some(galley.pos_from_cursor(egui::text::CCursor::new(index)).min.x)
}

/// The rectangles a character range covers, one per line it spans.
fn between(run: &Drawn, chars: Range<usize>) -> Vec<egui::Rect> {
    let (Some(start), Some(end)) =
        (column(run, chars.start), column(run, chars.end.max(chars.start)))
    else {
        return vec![run.rect];
    };
    if chars.end <= chars.start {
        return Vec::new();
    }
    let top = run.rect.min.y;
    let bottom = run.rect.max.y;
    vec![egui::Rect::from_min_max(
        egui::pos2(run.rect.min.x + start.min(end), top),
        egui::pos2(run.rect.min.x + start.max(end), bottom),
    )]
}

/// Paint the selection and the caret onto the page.
pub(crate) fn paint(
    painter: &egui::Painter, drawn: &[Drawn], source: &str, selection: Selection,
    palette: &crate::theme::Palette,
) {
    for rect in bands(drawn, source, selection.clone()) {
        painter.rect_filled(rect, 0.0, palette.selection);
    }
    if let Some(rect) = caret(drawn, source, selection.end) {
        painter.rect_filled(rect, 0.0, palette.accent);
    }
}

#[cfg(test)]
#[path = "page_tests.rs"]
mod tests;
