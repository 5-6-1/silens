//! The plain body's renderer instance: it owns the plain key layer's session handle.
//!
//! The text pixels are painted by the shell's shared text body, which the shell chooses for any
//! renderer whose `wants_text_body` answers true. This instance keeps the session that body's key
//! handlers read, for the whole life of the tab's configuration.

use egui::Ui;

use crate::configure::plain::session::SharedSession;
use crate::configure::{Render, View};

#[derive(Default)]
pub(crate) struct PlainRender {
    /// The plain key layer's state: cursors beyond the buffer's own, prompts, registers and view
    /// requests. The handle stays in this instance; the shell captures it once at creation.
    pub(super) session: SharedSession,
}

impl Render for PlainRender {
    fn draw(&mut self, _ui: &mut Ui, _view: &mut View<'_>) {
        // The shell never calls this: `wants_text_body` answers true, so it draws the text body.
    }

    fn wants_text_body(&self, _editable: bool) -> bool {
        true
    }

    fn plain_session_handle(&self) -> Option<SharedSession> {
        Some(self.session.clone())
    }
}
