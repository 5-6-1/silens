//! The page's own cursor: where the reader is inside the file, drawn on the projection.
//!
//! A click on the page is turned into a byte of the file — the same truth the source side keeps —
//! and the caret and its band are painted back onto the runs that cover that byte. Everything here
//! reads `flow::Drawn`, so the day the page draws itself nothing in this file changes.

use std::ops::Range;

use super::flow::Drawn;
use super::select;
use super::{apply, caret, flow, map, typing};

/// How long the caret stays lit, and then stays dark, before it comes back.
const BLINK: f64 = 0.53;

/// The page's cursor: the byte in the file, and what this frame laid out around it.
pub(crate) struct Page {
    caret: select::Selection,
    drawn: Vec<Drawn>,
    typing: typing::Typing,
    /// The text this page last laid out. Typing does not touch it: the picture keeps the shape the
    /// reader is looking at until something asks for a new projection.
    shown: String,
    asked: bool,
    /// Whether this frame's rectangles were handed over by the drawing pass instead of measured.
    given: bool,
    /// Whether the reader is holding the button down after a press on the text.
    dragging: bool,
    /// When the caret was last put down, so that it is lit the moment it arrives.
    blinked: f64,
}

impl Page {
    pub(crate) fn new() -> Self {
        Self {
            caret: select::Selection::default(),
            drawn: Vec::new(),
            typing: typing::Typing::new(),
            shown: String::new(),
            asked: true,
            given: false,
            dragging: false,
            blinked: 0.0,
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

    /// What the reader has selected, in bytes of the file.
    pub(crate) fn selection(&self) -> Range<usize> {
        self.caret.range()
    }

    /// Ask the next frame to project the file again, which is what a command or a refresh does.
    pub(crate) fn refresh(&mut self) {
        self.asked = true;
        self.caret = select::Selection::caret(self.caret.head);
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
        if !std::mem::take(&mut self.given) {
            self.drawn = flow::drawn(ui.ctx(), &laid, column, family, origin, body);
        }
        self.point_and_select(ui, &shown);
        let action = self.typing.frame(ui);
        if self.typing.focused {
            self.move_caret(ui, &shown);
        }
        let current = selection_is_current(source, &shown, &self.caret.range());
        let selected = self.caret.range();
        let command = current
            .then(|| apply::command_in(source, &mut self.caret.head, action, selected))
            .flatten();
        if command.is_some() || !current {
            self.caret = select::Selection::caret(self.caret.head);
            self.blinked = ui.input(|input| input.time);
        }
        let lit = self.caret_is_lit(ui);
        caret::paint(ui.painter(), &self.drawn, &shown, self.caret.range(), palette, lit);
        if self.typing.focused {
            // The caret blinks on its own clock; nothing else would ask for those frames.
            ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(BLINK));
        }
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

    /// Press, drag, double and triple click: everything the pointer does to the selection.
    fn point_and_select(&mut self, ui: &egui::Ui, shown: &str) {
        let (pressed, released, double, triple, shift, point, down, now) = ui.input(|input| {
            let pointer = &input.pointer;
            (
                pointer.button_pressed(egui::PointerButton::Primary),
                pointer.button_released(egui::PointerButton::Primary),
                pointer.button_double_clicked(egui::PointerButton::Primary),
                pointer.button_triple_clicked(egui::PointerButton::Primary),
                input.modifiers.shift,
                pointer.interact_pos(),
                pointer.any_down(),
                input.time,
            )
        });
        let Some(point) = point else {
            self.dragging &= !released;
            return;
        };
        if hit_at(&self.drawn, point).is_some() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Text);
        }
        if pressed && let Some(at) = caret::near(&self.drawn, shown, point) {
            self.typing.focus();
            // The focus arrives on the next frame, and nothing else would ask for that frame, so
            // the caret asked for here would never be painted.
            ui.ctx().request_repaint();
            self.blinked = now;
            self.dragging = true;
            self.caret = match (shift, picture_at(&self.drawn, point)) {
                (true, _) => self.caret.stretched_to(at),
                (false, Some(picture)) => select::Selection::span(picture.start, picture.end),
                (false, None) => select::Selection::caret(at),
            };
        } else if self.dragging
            && down
            && let Some(at) = caret::near(&self.drawn, shown, point)
        {
            self.caret = self.caret.stretched_to(at);
            self.blinked = now;
        }
        if released {
            self.dragging = false;
            let whole = match double {
                true => caret::word_at(&self.drawn, shown, point),
                false => triple.then(|| caret::run_at(&self.drawn, shown, point)).flatten(),
            };
            if let Some(whole) = whole {
                self.caret = select::Selection::span(whole.start, whole.end);
            }
        }
    }

    /// Arrow keys, Home, End and Ctrl+A, with Shift reaching the whole way.
    fn move_caret(&mut self, ui: &egui::Ui, shown: &str) {
        let (left, right, up, down, home, end, all, shift, now) = ui.input(|input| {
            let held = |key| input.key_pressed(key);
            (
                held(egui::Key::ArrowLeft),
                held(egui::Key::ArrowRight),
                held(egui::Key::ArrowUp),
                held(egui::Key::ArrowDown),
                held(egui::Key::Home),
                held(egui::Key::End),
                held(egui::Key::A) && input.modifiers.command,
                input.modifiers.shift,
                input.time,
            )
        });
        if all {
            self.caret = select::Selection::span(0, shown.len());
            return;
        }
        let at = self.caret.head;
        let target = if left {
            Some(caret::left(shown, at))
        } else if right {
            Some(caret::right(shown, at))
        } else if up {
            caret::above(&self.drawn, shown, at)
        } else if down {
            caret::below(&self.drawn, shown, at)
        } else if home {
            caret::line_start(&self.drawn, shown, at)
        } else if end {
            caret::line_end(&self.drawn, shown, at)
        } else {
            None
        };
        if let Some(target) = target {
            self.caret = match shift {
                true => self.caret.stretched_to(target),
                false => select::Selection::caret(target),
            };
            self.blinked = now;
        }
    }

    /// Whether the caret is in the lit half of its blink this frame.
    fn caret_is_lit(&self, ui: &egui::Ui) -> bool {
        if !self.typing.focused {
            return false;
        }
        if self.dragging {
            return true;
        }
        let now = ui.input(|input| input.time);
        ((now - self.blinked) % (BLINK * 2.0)) < BLINK
    }
}

/// The file offset under a point, if that point is over a run.
///
/// A click on the page itself goes through [`caret::near`], which also answers for the empty
/// space beside a line; this strict form is what the tests ask for.
#[cfg(test)]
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

#[cfg(test)]
#[path = "page_tests.rs"]
mod tests;
