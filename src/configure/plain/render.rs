//! The plain body, owned by the plain configuration.
//!
//! `PlainRender::body` draws the shared text view the shell gathered into the body environment
//! (`TextView`, defined in `configure::plain::text_view`). The pixels come from that shared
//! tool; this configuration is what decides when the plain body is drawn.

use egui::Ui;

use crate::configure::plain::session::PlainSession;
use crate::configure::{BodyEnv, Render, View};

#[derive(Default)]
pub(crate) struct PlainRender {
    /// The plain key layer's per-tab state: cursors beyond the buffer's own, and in time the rest
    /// of what the keys keep between frames.
    pub(super) session: PlainSession,
}

impl Render for PlainRender {
    fn draw(&mut self, _ui: &mut Ui, _view: &mut View<'_>) {
        // The shell never calls this: `body` answers `true`, so it draws the body itself.
    }

    fn wants_text_body(&self, _editable: bool) -> bool {
        true
    }

    fn body(&mut self, ui: &mut Ui, env: &mut BodyEnv<'_>, editable: bool) -> bool {
        if let Some(text) = env.text.as_deref_mut() {
            text.show(ui, editable);
        }
        true
    }

    fn take_plain_session(&mut self) -> Option<PlainSession> {
        Some(std::mem::take(&mut self.session))
    }

    fn put_plain_session(&mut self, session: PlainSession) {
        self.session = session;
    }

    fn plain_session(&self) -> Option<&PlainSession> {
        Some(&self.session)
    }
}
