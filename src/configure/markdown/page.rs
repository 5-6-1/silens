//! The page's own cursor: where the reader is inside the file, drawn on the projection.
//!
//! A click on the page is turned into a byte of the file — the same truth the source side keeps —
//! and the caret and its band are painted back onto the runs that cover that byte. Everything here
//! reads `flow::Drawn`, so the day the page draws itself nothing in this file changes.

use std::ops::Range;

use super::flow::Drawn;
use super::{apply, caret, flow, map, typing};
use crate::configure::Command;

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
    /// Whether the page takes the keyboard: set by a press on the page, cleared by a press
    /// anywhere else. A text editor does not need a focused field to hear the keys.
    active: bool,
}

impl Page {
    pub(crate) fn new() -> Self {
        Self {
            drawn: Vec::new(),
            typing: typing::Typing::new(),
            shown: String::new(),
            given: false,
            dragging: false,
            // A page that opens is the thing the reader means to type into, the way a document
            // opens in an editor; a press anywhere else takes the keyboard away again.
            active: true,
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
        // A press decides who owns the keyboard: the page, or whatever else was clicked.
        let page_rect = egui::Rect::from_min_size(origin, egui::vec2(column, 10_000.0));
        if let Some(point) = ui.input(|input| {
            input.pointer.any_pressed().then(|| input.pointer.interact_pos()).flatten()
        }) {
            self.active = page_rect.contains(point);
        }
        self.point_and_select(ui, &shown, &mut commands);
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
        let typing_here = self.active && !elsewhere;
        let typed = typing_here.then(|| keystrokes(ui, &shown, selected.clone(), caret)).flatten();
        let action = self.typing.frame(ui);
        if let Some(command) = typed {
            commands.push(command);
        }
        if typing_here {
            self.move_caret(ui, &shown, caret, &mut commands);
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
        caret::paint(ui.painter(), &self.drawn, &shown, selected, palette, true);
        commands
    }

    /// Press, drag, double and triple click: everything the pointer does to the selection.
    fn point_and_select(&mut self, ui: &egui::Ui, shown: &str, commands: &mut Vec<Command>) {
        let (pressed, released, double, triple, shift, point, down) = ui.input(|input| {
            let pointer = &input.pointer;
            (
                pointer.button_pressed(egui::PointerButton::Primary),
                pointer.button_released(egui::PointerButton::Primary),
                pointer.button_double_clicked(egui::PointerButton::Primary),
                pointer.button_triple_clicked(egui::PointerButton::Primary),
                input.modifiers.shift,
                pointer.interact_pos(),
                pointer.any_down(),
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
        let (left, right, up, down, home, end, all, shift) = ui.input(|input| {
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
        }
    }
}

/// The bytes the editor is showing as selected, or the caret alone when it has no selection.
fn span(caret: usize, selection: Option<(usize, usize)>) -> Range<usize> {
    match selection {
        Some((anchor, head)) => anchor.min(head)..anchor.max(head),
        None => caret..caret,
    }
}

/// What a copy or a cut takes: the bytes for the clipboard, and (for a cut) the edit that
/// removes them, so the words can come back with one undo.
pub(super) fn take(
    shown: &str, span: Range<usize>, cut: bool,
) -> Option<(String, Option<crate::configure::Command>)> {
    let text = shown.get(span.clone())?;
    if text.is_empty() {
        return None;
    }
    let edit =
        cut.then(|| crate::configure::Command::Edit { span: span.clone(), text: String::new() });
    Some((text.to_owned(), edit))
}

/// The typing the page takes for itself this frame: text, paste, Enter, Backspace and Delete, each
/// turned into one edit of the file. Taking the events (rather than leaving them to a focused
/// field) is what lets a reader click and type.
fn keystrokes(
    ui: &egui::Ui, shown: &str, selected: Range<usize>, caret: usize,
) -> Option<crate::configure::Command> {
    let replace = |text: &str| crate::configure::Command::Edit {
        span: selected.clone(),
        text: text.to_owned(),
    };
    let erase = |span: Range<usize>| crate::configure::Command::Edit { span, text: String::new() };
    ui.input_mut(|input| {
        let mut taken = None;
        input.events.retain(|event| {
            if taken.is_some() {
                return true;
            }
            let command = match event {
                egui::Event::Text(text) if !text.is_empty() => Some(replace(text)),
                egui::Event::Paste(text) if !text.is_empty() => Some(replace(text)),
                egui::Event::Key { key: egui::Key::Enter, pressed: true, .. } => {
                    Some(replace("\n"))
                }
                egui::Event::Key { key: egui::Key::Backspace, pressed: true, .. } => {
                    Some(erase(match selected.is_empty() {
                        true => caret::left(shown, caret)..caret,
                        false => selected.clone(),
                    }))
                }
                egui::Event::Key { key: egui::Key::Delete, pressed: true, .. } => {
                    Some(erase(match selected.is_empty() {
                        true => caret..caret::right(shown, caret),
                        false => selected.clone(),
                    }))
                }
                _ => None,
            };
            taken = command;
            taken.is_none()
        });
        taken
    })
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
