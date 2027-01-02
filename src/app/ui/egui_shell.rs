//! egui's implementation of the command shell port; it disappears together with egui.

use crate::app::shell_port::ShellPort;
use crate::configure::input::{Key, Modifiers};

impl ShellPort for egui::Context {
    fn copy_text(&self, text: String) {
        egui::Context::copy_text(self, text);
    }

    fn send_shortcut(&self, key: Key, modifiers: Modifiers) {
        let key = egui::Key::from(key);
        let modifiers = egui::Modifiers::from(modifiers);
        self.input_mut(|input| {
            for pressed in [true, false] {
                input.events.push(egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers,
                });
            }
        });
    }

    fn close_window(&self) {
        self.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    fn request_repaint(&self) {
        egui::Context::request_repaint(self);
    }

    fn request_repaint_after(&self, after: std::time::Duration) {
        egui::Context::request_repaint_after(self, after);
    }
}
