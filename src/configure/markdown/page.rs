//! The page's own cursor: where the reader is inside the file, drawn on the projection.
//!
//! A click on the page is turned into a byte of the file — the same truth the source side keeps —
//! and the caret and its band are painted back onto the runs that cover that byte. Everything here
//! reads `flow::Drawn`, so the day the page draws itself nothing in this file changes.

use std::ops::Range;

use super::flow::Drawn;
use super::page_keys::{keystrokes, note, take, verbose};
use super::{apply, caret, flow, map, typing};

/// The page's cursor: what this frame laid out, and where the editor's caret falls on it. The caret
/// itself lives in the editor (`app::doc::Doc`); the page reads it every frame and asks it to move.
pub(crate) struct Page {
    pub(super) drawn: Vec<Drawn>,
    pub(super) typing: typing::Typing,
    /// The text this page last laid out. Typing does not touch it: the picture keeps the shape the
    /// reader is looking at until something asks for a new projection.
    shown: String,
    /// Width the current projection was laid out at. A column opening, or the window changing
    /// size, moves the right edge; keeping the old line breaks would clip the text at the new edge.
    laid_width: f32,
    /// Whether the next drawing pass has to lay the page out again. Set by the things that count
    /// as asking for a new projection — a command, leaving a block, saving, switching.
    fresh: bool,
    /// Whether this frame's rectangles were handed over by the drawing pass instead of measured.
    given: bool,
    /// Whether the reader is holding the button down after a press on the text.
    pub(super) dragging: bool,
    /// The byte the reader pressed on, so a drag that spans no frame still knows where it began.
    pub(super) anchor: Option<usize>,
    /// The bytes the reader typed since the last projection. They are drawn as characters while
    /// everything else on the page stays rendered — the reader's words have to appear, and an
    /// earlier bold word must not turn back into its `**` while they keep typing.
    lit: Option<Range<usize>>,
    /// Where the last projection was drawn. A scroll moves the column, and the rectangles kept
    /// from before would paint the old screen over the new offset.
    origin: Option<egui::Pos2>,
}

impl Page {
    pub(crate) fn new() -> Self {
        Self {
            drawn: Vec::new(),
            typing: typing::Typing::new(),
            shown: String::new(),
            laid_width: 0.0,
            fresh: true,
            given: false,
            dragging: false,
            anchor: None,
            lit: None,
            origin: None,
        }
    }

    /// Whether the page has to be laid out again before it can be drawn.
    pub(crate) fn wants_layout(&self) -> bool {
        self.fresh || self.drawn.is_empty()
    }

    /// The page starts drawing somewhere else this frame: a scroll moved the column, and the
    /// rectangles kept from the last pass are where the text used to be. Reusing them would paint
    /// the old screen over the new offset, which is a page that cannot be scrolled.
    pub(crate) fn moved_to(&mut self, origin: egui::Pos2) -> bool {
        let moved = self.origin.is_some_and(|seen| seen != origin);
        if moved {
            self.refresh();
        }
        self.origin = Some(origin);
        moved
    }

    /// Ask for a new projection: the command that just ran changed what the page should look like.
    pub(crate) fn refresh(&mut self) {
        self.fresh = true;
        self.lit = None;
    }

    /// A new width for the page. The line breaks belong to the width they were laid out at, so a
    /// column opening or the window changing size asks for a new projection, as 「刷新」 does.
    pub(crate) fn fit(&mut self, width: f32) {
        if (width - self.laid_width).abs() <= 0.5 {
            return;
        }
        self.laid_width = width;
        self.refresh();
    }

    /// The reader typed: `span` is what the edit put into the file, in bytes.
    pub(crate) fn typed(&mut self, span: Range<usize>) {
        self.fresh = true;
        // Typing is a burst of small inserts at the same place: keep one span covering the run so a
        // word typed key by key does not leave a trail of single-character literals behind.
        self.lit = match self.lit.take() {
            Some(lit) if lit.end == span.start => Some(lit.start..span.end),
            _ => Some(span),
        };
    }

    /// The bytes to draw as characters rather than as the marks they spell out.
    pub(crate) fn literal(&self) -> Option<Range<usize>> {
        self.lit.clone()
    }

    /// Hand the page the rectangles this frame drew, so the caret sits on what is on screen.
    pub(crate) fn place(&mut self, drawn: Vec<Drawn>, source: &str) {
        self.drawn = drawn;
        self.shown = source.to_owned();
        self.fresh = false;
        self.given = true;
    }

    /// Hand back the rectangles a repaint just drew, without claiming they came from the file.
    pub(crate) fn keep(&mut self, drawn: Vec<Drawn>) {
        self.drawn = drawn;
        self.given = true;
    }

    /// The rectangles the previous drawing pass allocated, for furniture that must sit below text.
    pub(crate) fn rects(&self) -> &[Drawn] {
        &self.drawn
    }

    /// What the reader has selected, in bytes of the file.
    pub(crate) fn selection(
        &self, caret: usize, selection: Option<(usize, usize)>,
    ) -> Range<usize> {
        span(caret, selection)
    }

    /// Point, type and paint: the whole per-frame life of the page's cursor.
    ///
    /// Returns whether the file changed. A click puts the cursor on the byte it landed on and
    /// hands the focus to the invisible field; keys then edit that byte of the source, so the
    /// page never holds a copy of the text.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn frame(
        &mut self, ui: &mut egui::Ui, source: &str, column: f32, family: egui::FontFamily,
        origin: egui::Pos2, palette: &crate::theme::Palette, body: f32, caret: usize,
        selection: Option<(usize, usize)>,
    ) -> Vec<crate::configure::Command> {
        // The page keeps the shape it was last projected with. Typing moves bytes and the caret
        // over that shape; the shape is only rebuilt when something asks for it (a command, a move
        // to another block, a save), which is what keeps a keystroke from re-flowing the page.
        let shown = self.shown.clone();
        // The caret lives in the file, the rectangles come from the last projection. While the two
        // disagree the caret is drawn at the last byte the page can speak for, so typing keeps a
        // caret on the line being typed instead of jumping back to the start of the page.
        let caret_on_page = clamp(&shown, caret);
        let laid = map::blocks(&shown);
        // The page was already drawn by whoever had a `Ui` in hand; only a page that was not
        // placed has to measure itself here.
        if !std::mem::take(&mut self.given) {
            self.drawn = flow::drawn(ui.ctx(), &laid, column, family, origin, body);
        }
        let mut commands = Vec::new();
        // Only a press on the page itself moves the caret. The toolbar, the outline and the menu
        // bar are all part of the same window, and a press there is not a request to move a cursor
        // — the outline's own rows are links, and a click that both jumps and moves the caret is
        // two answers to one press. The page is its column plus whatever hangs outside it.
        let bottom = self.drawn.iter().map(|run| run.rect.bottom()).fold(origin.y, f32::max);
        let column = egui::Rect::from_min_size(origin, egui::vec2(body, bottom - origin.y + 24.0));
        let mut page = self.drawn.iter().fold(column, |rect, run| rect.union(run.rect));
        page.min.x -= 48.0; // a press beside a line means that line: its markers sit left of it
        self.point_and_select(ui, page, &shown, &mut commands);
        let selected = span(caret, selection);
        // egui turns the copy and cut chords into `Event::Copy` / `Event::Cut` rather than key
        // presses, and they are taken here before the invisible field sees them: it would
        // otherwise answer a copy of its own (empty) text, because it is not the document.
        let (copied, cut) = ui.input_mut(|input| {
            let copied = input.events.contains(&egui::Event::Copy);
            let cut = input.events.contains(&egui::Event::Cut);
            if copied || cut {
                input.events.retain(|event| !matches!(event, egui::Event::Copy | egui::Event::Cut));
            }
            (copied, cut)
        });
        if let Some((text, edit)) =
            (copied || cut).then(|| take(&shown, selected.clone(), cut)).flatten()
        {
            ui.ctx().copy_text(text);
            commands.extend(edit);
        }
        // The event stream is the page's keyboard. Taking it here, rather than through a focused
        // field, is what makes a click on the text enough to type into it: focus arrives a frame
        // late (or not at all, once the click lands on something that is not a widget). The events
        // are taken before the field runs, so a keystroke is one edit and not two.
        let elsewhere =
            ui.ctx().memory(|memory| memory.focused().is_some_and(|id| id != self.typing.id()));
        // The page owns the keyboard whenever no other widget has claimed it. Deciding that from
        // where the last press landed was wrong: a press in the margin, on a title bar or on any
        // wording that is not a field still means "I am reading and editing this document", and
        // nothing typed at all when the press was judged to be elsewhere.
        let typing_here = !elsewhere;
        if typing_here && !self.typing.focused {
            // Kept focused so the IME has a caret to compose against, never so that keys arrive.
            self.typing.focus();
        }
        let (presses, keys) = ui.input(|input| {
            let keys = input
                .events
                .iter()
                .filter(|event| {
                    matches!(event, egui::Event::Text(_) | egui::Event::Key { pressed: true, .. })
                })
                .count();
            (input.pointer.any_pressed(), keys)
        });
        let typed = match typing_here {
            true => keystrokes(ui, &shown, source, caret, selected.clone(), caret_on_page),
            false => Vec::new(),
        };
        // A frame that saw keys the page did not take is a bug the reader cannot describe: they
        // press a letter and nothing happens. Write those down always, and every frame only when
        // asked, so the report can be answered from a file instead of a guess.
        if keys > 0 && !typing_here || verbose() && (presses || keys > 0 || !typed.is_empty()) {
            let focus = ui.ctx().memory(|memory| memory.focused());
            note(&format!(
                "frame: press={presses} elsewhere={elsewhere} focus={focus:?} typing={} \
                 typing_here={typing_here} keys={keys} typed={} caret={caret}",
                self.typing.id().short_debug_format(),
                typed.len()
            ));
        }
        let action = self.typing.frame(ui);
        commands.extend(typed);
        if typing_here {
            self.move_caret(ui, &shown, caret_on_page, &mut commands);
        }
        let current = selection_is_current(source, &shown, &selected);
        let mut head = caret;
        if let Some(command) = current
            .then(|| apply::command_in(source, &mut head, action, selected.clone()))
            .flatten()
        {
            commands.push(command);
        }
        // A caret that blinks out reads as "gone" the moment a reader looks for it, and one that
        // only shows while the invisible field happens to hold the focus vanishes whenever a
        // click lands anywhere else. The page is the editor's view, so its caret is simply there.
        let lit = span(
            caret_on_page,
            selection.map(|(anchor, head)| (clamp(&shown, anchor), clamp(&shown, head))),
        );
        caret::paint(ui.painter(), &self.drawn, &shown, lit, palette, true);
        commands
    }
}

/// The bytes the editor is showing as selected, or the caret alone when it has no selection.
fn span(caret: usize, selection: Option<(usize, usize)>) -> Range<usize> {
    match selection {
        Some((anchor, head)) => anchor.min(head)..anchor.max(head),
        None => caret..caret,
    }
}

/// The file offset under a point, if that point is over a run: the strict form the tests ask
/// for, where [`caret::near`] would also answer for the empty space beside a line.
#[cfg(test)]
pub(crate) fn offset_at(source: &str, drawn: &[Drawn], point: egui::Pos2) -> Option<usize> {
    let hit = hit_at(drawn, point)?;
    super::select::byte_of_char(source, &hit.run, hit.char_at(point))
}

pub(super) fn hit_at(drawn: &[Drawn], point: egui::Pos2) -> Option<&Drawn> {
    drawn.iter().filter(|run| run.rect.contains(point)).min_by(|left, right| {
        let left = left.rect.width() * left.rect.height();
        let right = right.rect.width() * right.rect.height();
        left.total_cmp(&right)
    })
}

/// A byte of the file the page can speak for: the last character boundary at or before it.
fn clamp(shown: &str, at: usize) -> usize {
    let mut at = at.min(shown.len());
    while at > 0 && !shown.is_char_boundary(at) {
        at -= 1;
    }
    at
}

/// The line whose task box sits under `point`: the box is a thing to press, not a caret place.
/// How far past the box a press still counts: the ring is drawn outside the glyph.
const BOX: egui::Vec2 = egui::vec2(14.0, 5.0);

pub(super) fn task_at(drawn: &[Drawn], point: egui::Pos2) -> Option<usize> {
    drawn
        .iter()
        // The ring is wider than the glyph: the whole leading gutter counts as the box.
        .find(|run| run.run.text.starts_with(['☐', '☑']) && run.rect.expand2(BOX).contains(point))
        .map(|run| run.run.source.start)
}

/// A painted image has no cells: clicking it selects its whole Markdown construct.
pub(super) fn picture_at(drawn: &[Drawn], point: egui::Pos2) -> Option<Range<usize>> {
    let hit = hit_at(drawn, point)?;
    hit.galley.is_none().then(|| hit.run.picture.clone()).flatten()
}

/// The words and the address of the picture under `point`, with the span they are written in.
///
/// One run is the whole `![description](address)`: the reader edits the two things it holds.
pub(super) fn picture_ask(
    drawn: &[Drawn], shown: &str, point: egui::Pos2,
) -> Option<(Range<usize>, String, String)> {
    let hit = hit_at(drawn, point)?;
    if hit.galley.is_some() {
        return None;
    }
    let span = hit.run.picture.clone()?;
    let url = hit.run.url.clone().unwrap_or_default();
    // A block picture keeps the whole `![description](address)` as its run, because that is the
    // text a reader edits; the description is the part between the brackets.
    let raw = shown.get(span.clone()).unwrap_or_default();
    let alt = raw
        .strip_prefix("![")
        .and_then(|rest| rest.split_once("]("))
        .map(|(alt, _)| alt.to_owned())
        .unwrap_or_default();
    Some((span, alt, url))
}

/// A range captured from an older frame must still denote the same source text.
fn selection_is_current(source: &str, shown: &str, selection: &Range<usize>) -> bool {
    selection.is_empty()
        || matches!(
            (source.get(selection.clone()), shown.get(selection.clone())),
            (Some(current), Some(painted)) if current == painted
        )
}

#[cfg(test)]
#[path = "page_tests.rs"]
mod tests;

/// The address of the link under the pointer, if the pointer is on the link's own text.
///
/// [`caret::near`] answers for the nearest run even when nothing is under the pointer, which made
/// a click several lines away land on a link in the same column. A link is clickable where it is
/// drawn, so this only looks at the rectangles themselves.
pub(super) fn link_under(drawn: &[Drawn], point: egui::Pos2) -> Option<String> {
    let slack = egui::vec2(1.0, 1.0);
    drawn
        .iter()
        .find(|run| run.run.url.is_some() && run.rect.expand2(slack).contains(point))
        .and_then(|run| run.run.url.clone())
}
