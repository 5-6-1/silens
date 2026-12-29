//! The plain body, owned by the plain configuration.
//!
//! `PlainRender::body` answers the host's plain-text hook, which routes to the shared text viewer
//! (`App::viewer_body`, defined in `configure::plain::body`). The pixels come from that shared
//! viewer; this configuration is what decides when the plain body is drawn.

use egui::Ui;

use crate::configure::plain::session::PlainSession;
use crate::configure::{Host, Render, View};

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

    fn body(&mut self, ui: &mut Ui, host: &mut dyn Host, _editable: bool) -> bool {
        host.plain_text_body(ui);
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
