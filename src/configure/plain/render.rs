//! The plain body, owned by the plain configuration.
//!
//! `PlainRender::body` answers the host's plain-text hook, which routes to the shared text viewer
//! (`App::viewer_body`, defined in `configure::plain::body`). The pixels come from that shared
//! viewer; this configuration is what decides when the plain body is drawn.

use egui::Ui;

use crate::configure::{Host, Render, View};

pub(crate) struct PlainRender;

impl Render for PlainRender {
    fn draw(&mut self, _ui: &mut Ui, _view: &mut View<'_>) {
        // The shell never calls this: `body` answers `true`, so it draws the body itself.
    }

    fn body(&mut self, ui: &mut Ui, host: &mut dyn Host) -> bool {
        host.plain_text_body(ui);
        true
    }
}
