//! What the pointer and the keys do to the page's selection and caret.
//!
//! Kept beside `page` rather than inside it: the page's job is to draw what a projection found,
//! and these are the two ways the reader asks for a different byte to be the caret.

use super::page::{Page, hit_at, link_at, picture_ask, picture_at, task_at};
use crate::configure::Command;
use crate::configure::markdown::caret;

impl Page {
    /// Press, drag, double and triple click: everything the pointer does to the selection.
    pub(super) fn point_and_select(
        &mut self, ui: &egui::Ui, page: egui::Rect, shown: &str, commands: &mut Vec<Command>,
    ) {
        let (pressed, released, double, triple, shift, point, down, press) = ui.input(|input| {
            let pointer = &input.pointer;
            (
                pointer.button_pressed(egui::PointerButton::Primary),
                pointer.button_released(egui::PointerButton::Primary),
                pointer.button_double_clicked(egui::PointerButton::Primary),
                pointer.button_triple_clicked(egui::PointerButton::Primary),
                input.modifiers.shift,
                pointer.interact_pos(),
                pointer.any_down(),
                // Where the button went down, not where the finger is now: a press and a move can
                // arrive in the same frame, and then the anchor would land on the character the
                // reader dragged onto rather than the one they started from.
                pointer.press_origin(),
            )
        });
        let Some(point) = point else {
            self.dragging &= !released;
            return;
        };
        if !page.contains(point) {
            self.dragging &= !released;
            return;
        }
        // What is under the pointer decides what pressing there would do: a box, a link and a
        // picture are things to act on, so they show the hand; text shows the text cursor.
        if std::env::var("JUST_OPEN_TASK_DEBUG").is_ok() && (pressed || released) {
            eprintln!(
                "ps: point={point:?} pressed={pressed} released={released} in_page={} runs={} near={:?} task={:?}",
                page.contains(point),
                self.drawn.len(),
                caret::near(&self.drawn, shown, point),
                task_at(&self.drawn, point)
            );
            for run in &self.drawn {
                if run.run.text.starts_with(['☐', '☑', '•']) {
                    eprintln!("  marker {:?} rect={:?}", run.run.text, run.rect);
                }
            }
        }
        let icon = if task_at(&self.drawn, point).is_some()
            || picture_at(&self.drawn, point).is_some()
            || caret::near(&self.drawn, shown, point)
                .and_then(|at| link_at(&self.drawn, at))
                .is_some()
        {
            egui::CursorIcon::PointingHand
        } else if hit_at(&self.drawn, point).is_some() {
            egui::CursorIcon::Text
        } else {
            egui::CursorIcon::Default
        };
        ui.ctx().set_cursor_icon(icon);
        // A double click on a picture asks what it should show: the description a reader hears and
        // the file it reads from are both in its source, so the answer replaces that one span.
        if released
            && double
            && let Some((span, alt, url)) = picture_ask(&self.drawn, shown, point)
        {
            super::picture::set_ask(
                ui.ctx(),
                Some(super::picture::PictureAsk { alt, url, span, opened: 0.0 }),
            );
            ui.ctx().request_repaint();
            return;
        }
        let anchor_point = press.unwrap_or(point);
        // A box in front of a task line is a thing to press, not a place to put a caret: a reader
        // who clicks it wants the task to change, the way a box on paper does. The box is answered
        // before a caret is asked for, because the ring is drawn a little above the line's own box.
        if pressed && let Some(boxed) = task_at(&self.drawn, point) {
            self.typing.focus();
            ui.ctx().request_repaint();
            commands.push(Command::Task { at: boxed });
            return;
        }
        if pressed && let Some(at) = caret::near(&self.drawn, shown, anchor_point) {
            self.typing.focus();
            // The focus arrives on the next frame, and nothing else would ask for that frame, so
            // the caret asked for here would never be painted.
            ui.ctx().request_repaint();
            if let Some(address) = link_at(&self.drawn, at) {
                // A link is something to follow, not a place to put a caret: the reader clicked
                // the address the file wrote, so hand it to the shell that opens addresses.
                ui.ctx().open_url(egui::OpenUrl::new_tab(address));
                return;
            }
            self.dragging = true;
            self.anchor = Some(at);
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
            // The drag itself already built the selection frame by frame; the anchor only says
            // where it began, so a release with no motion keeps the caret where it is.
            self.anchor = None;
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
    pub(super) fn move_caret(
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
