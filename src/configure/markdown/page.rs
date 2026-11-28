//! The page's own cursor: where the reader is inside the file, drawn on the projection.
//!
//! A click on the page is turned into a byte of the file — the same truth the source side keeps —
//! and the caret and its band are painted back onto the runs that cover that byte. Everything here
//! reads `flow::Drawn`, so the day the page draws itself nothing in this file changes.

use std::ops::Range;

use super::flow::Drawn;
use super::{apply, caret, flow, map, typing};
use crate::configure::Command;

/// How long the caret stays lit, and then stays dark, before it comes back.
const BLINK: f64 = 0.53;

/// The page's cursor: what this frame laid out, and where the editor's caret falls on it.
///
/// The caret itself is not kept here. It lives in the editor (`app::doc::Doc`), which is what the
/// status bar, undo and typing already use; the page reads it every frame and asks for it to move
/// by [`crate::Command::Caret`]. One source, one cursor.
pub(crate) struct Page {
    drawn: Vec<Drawn>,
    typing: typing::Typing,
    /// The text this page last laid out. Typing does not touch it: the picture keeps the shape the
    /// reader is looking at until something asks for a new projection.
    shown: String,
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
            drawn: Vec::new(),
            typing: typing::Typing::new(),
            shown: String::new(),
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
        // The picture is the file. A projection that lags would answer the caret from the wrong
        // rectangles — that is what made a cursor land at the start of a line after typing — so a
        // page that is behind lays itself out again before anything is drawn from it.
        if self.shown != source {
            self.shown = source.to_owned();
        }
        let shown = self.shown.clone();
        let laid = map::blocks(&shown);
        // The page was already drawn by whoever had a `Ui` in hand; only a page that was not
        // placed has to measure itself here.
        if !std::mem::take(&mut self.given) {
            self.drawn = flow::drawn(ui.ctx(), &laid, column, family, origin, body);
        }
        let mut commands = Vec::new();
        self.point_and_select(ui, &shown, &mut commands);
        let action = self.typing.frame(ui);
        if self.typing.focused {
            self.move_caret(ui, &shown, caret, &mut commands);
        }
        let selected = span(caret, selection);
        let current = selection_is_current(source, &shown, &selected);
        let mut head = caret;
        if let Some(command) = current
            .then(|| apply::command_in(source, &mut head, action, selected.clone()))
            .flatten()
        {
            commands.push(command);
            self.blinked = ui.input(|input| input.time);
        }
        let lit = self.caret_is_lit(ui);
        caret::paint(ui.painter(), &self.drawn, &shown, selected, palette, lit);
        if self.typing.focused {
            // The caret blinks on its own clock; nothing else would ask for those frames.
            ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(BLINK));
        }
        commands
    }

    /// Press, drag, double and triple click: everything the pointer does to the selection.
    fn point_and_select(&mut self, ui: &egui::Ui, shown: &str, commands: &mut Vec<Command>) {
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
            commands.push(match (shift, picture_at(&self.drawn, point)) {
                (true, _) => Command::Caret { at, extend: true },
                (false, Some(picture)) => Command::Select { span: picture },
                (false, None) => Command::Caret { at, extend: false },
            });
        } else if self.dragging
            && down
            && let Some(at) = caret::near(&self.drawn, shown, point)
        {
            commands.push(Command::Caret { at, extend: true });
            self.blinked = now;
        }
        if released {
            self.dragging = false;
            let whole = match double {
                true => caret::word_at(&self.drawn, shown, point),
                false => triple.then(|| caret::run_at(&self.drawn, shown, point)).flatten(),
            };
            if let Some(whole) = whole {
                commands.push(Command::Select { span: whole });
            }
        }
    }

    /// Arrow keys, Home, End and Ctrl+A, with Shift reaching the whole way.
    fn move_caret(
        &mut self, ui: &egui::Ui, shown: &str, caret: usize,
        commands: &mut Vec<crate::configure::Command>,
    ) {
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
            commands.push(Command::Select { span: 0..shown.len() });
            return;
        }
        let at = caret;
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
            commands.push(Command::Caret { at: target, extend: shift });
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

/// The bytes the editor is showing as selected, or the caret alone when it has no selection.
fn span(caret: usize, selection: Option<(usize, usize)>) -> Range<usize> {
    match selection {
        Some((anchor, head)) => anchor.min(head)..anchor.max(head),
        None => caret..caret,
    }
}

/// The file offset under a point, if that point is over a run.
///
/// A click on the page itself goes through [`caret::near`], which also answers for the empty
/// space beside a line; this strict form is what the tests ask for.
#[cfg(test)]
pub(crate) fn offset_at(source: &str, drawn: &[Drawn], point: egui::Pos2) -> Option<usize> {
    let hit = hit_at(drawn, point)?;
    super::select::byte_of_char(source, &hit.run, hit.char_at(point))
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
