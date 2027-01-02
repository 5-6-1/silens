//! The plain body's renderer instance.
//!
//! The text pixels are painted by the shell's shared text body, which the shell chooses for any
//! renderer whose `wants_text_body` answers true. The key layer's state belongs to the tab's
//! configuration instance next to this renderer, not to the renderer itself.

use egui::Ui;

use crate::configure::{Render, View};

#[derive(Default)]
pub(crate) struct PlainRender;

impl Render for PlainRender {
    fn draw(&mut self, _ui: &mut Ui, _view: &mut View<'_>) {
        // The shell never calls this: `wants_text_body` answers true, so it draws the text body.
    }

    fn wants_text_body(&self, _editable: bool, _bytes: u64) -> bool {
        true
    }
}
