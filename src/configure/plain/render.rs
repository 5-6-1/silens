//! The plain body, owned by the plain configuration.
//!
//! What it draws is still the shared text viewer (`crate::app::view::viewer_body`): the viewer is a
//! library, and this is the one line that says *who* decides to put it on screen. Moving the driver
//! itself here is the next step; until then the host hands it the same call the shell used to make,
//! so the pixels cannot move.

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
