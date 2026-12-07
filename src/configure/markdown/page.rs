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
    /// Whether the next pass has to lay the page out again: a command asked for a new projection.
    fresh: bool,
    /// Rectangles handed over by the drawing pass instead of measured this frame.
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
    /// When the caret was last put somewhere: solid for half a blink after that, so a keystroke
    /// is never hidden by the dark half.
    woken: Option<f64>,
    /// The byte the caret was on last frame, so a move can wake it.
    woken_at: Option<usize>,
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
            woken: None,
            woken_at: None,
        }
    }

    /// Whether the page has to be laid out again before it can be drawn.
    pub(crate) fn wants_layout(&self) -> bool {
        self.fresh || self.drawn.is_empty()
    }

    /// The page starts somewhere else this frame: the kept rectangles are where the text used to be,
    /// and painting them over the new offset is a page that cannot be scrolled.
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

    /// The reader typed: `span` is the range the edit covered and `len` the bytes it wrote there.
    pub(crate) fn typed(&mut self, span: Range<usize>, len: usize) {
        self.fresh = true;
        self.lit = typed_window(self.lit.take(), span, len);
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
        // Only what the scroll area shows is the page. Laid out, the page reaches past the
        // viewport in both directions: scrolled halfway, earlier lines sit above it, and the
        // toolbar is drawn in the same layer and the same column. Without this bound a press on
        // the toolbar lands on one of those unseeable lines — the caret moves there and the page
        // scrolls to it, so pressing a menu looks like the page walking out from under the hand.
        let page = page.intersect(ui.clip_rect());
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
        // A language row keeps the keyboard to itself, including the frame it commits or cancels on:
        // that frame the field has already given the focus up, and the same Enter would otherwise
        // also be taken as an edit of the document.
        let typing_here = !elsewhere && !super::flow_code_row::busy(ui.ctx());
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
            true => keystrokes(
                ui,
                &shown,
                source,
                caret,
                selected.clone(),
                caret_on_page,
                self.literal(),
            ),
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
        let typed_something = !typed.is_empty();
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
        // A caret blinks, the way every editor's does, and typing or moving brings it back solid:
        // a caret that is dark at the moment a key is pressed makes the reader think the keystroke
        // was lost. The half second is the beat Windows itself uses.
        let now = ui.input(|input| input.time);
        if typed_something || self.woken_at != Some(caret) {
            self.woken = Some(now);
        }
        self.woken_at = Some(caret);
        let (lit_again, left) = blink(now - self.woken.unwrap_or(now));
        // An unfocused window keeps the caret lit and stops asking for frames: only the window the
        // reader is in needs a beat.
        let focused = ui.input(|input| input.focused);
        let lit_again = lit_again || !focused;
        if focused {
            ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(left));
        }
        let lit = span(
            caret_on_page,
            selection.map(|(anchor, head)| (clamp(&shown, anchor), clamp(&shown, head))),
        );
        // One caret at a time: while a language row holds the keyboard, the field draws its own,
        // and a second one blinking on the page would say the typing lands in two places.
        let in_field = super::flow_code_row::busy(ui.ctx());
        caret::paint(ui.painter(), &self.drawn, &shown, lit, palette, lit_again && !in_field);
        commands
    }
}

pub(super) mod hit;

#[cfg(test)]
pub(crate) use hit::offset_at;
pub(super) use hit::{blink, clamp, hit_at, link_under, picture_ask, picture_at, span, task_at};

/// A range captured from an older frame must still denote the same source text.
fn selection_is_current(source: &str, shown: &str, selection: &Range<usize>) -> bool {
    selection.is_empty()
        || matches!(
            (source.get(selection.clone()), shown.get(selection.clone())),
            (Some(current), Some(painted)) if current == painted
        )
}

/// Where the bytes drawn as written sit after one edit: `span` is what the edit covered, `len` the
/// bytes it wrote there.
///
/// Typing opens the window on the characters just written and keeps it open while the reader goes
/// on typing, so a word spelled key by key does not leave a trail of one-character windows behind.
/// A deletion never opens one: a word the page is already rendering stays rendered when a letter
/// inside it goes — the reader deleted a letter they could see, not a mark. A deletion that reaches
/// into an open window closes it, and the page renders again: the bytes they just took out were the
/// ones on screen as characters, so what is left is the file's own markup, drawn as markup. Keeping
/// the window open there is what turned `**abc**` into `**ac**` on screen after one backspace.
fn typed_window(
    previous: Option<Range<usize>>, span: Range<usize>, len: usize,
) -> Option<Range<usize>> {
    if len > 0 {
        let written = span.start..span.start + len;
        return match previous {
            // Written inside the window or right at its end: it grows by what was written.
            Some(lit) if lit.start <= written.start && written.start <= lit.end => {
                Some(lit.start..lit.end + len)
            }
            // Written just before it: the window keeps its bytes and moves along with them.
            Some(lit) if written.end == lit.start => Some(written.start..lit.end),
            _ => Some(written),
        };
    }
    let lit = previous?;
    let (start, end) = (span.start, span.end.max(span.start));
    if start >= lit.end {
        return Some(lit);
    }
    if end <= lit.start {
        // Every byte the window keeps moves left by what was taken out before it.
        let taken = end - start;
        return Some(lit.start - taken..lit.end - taken);
    }
    None
}

#[cfg(test)]
#[path = "page_press_tests.rs"]
mod press_tests;
#[cfg(test)]
#[path = "page_tests.rs"]
mod tests;
