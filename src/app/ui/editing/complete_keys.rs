//! The keys a popup owns while it is open.
//!
//! They are removed from the frame's event list before the editor sees them, because the editor
//! would otherwise take Up/Down as caret movement and Enter as a newline while the reader is
//! picking a candidate. Removing the event is the whole mechanism: there is no flag the keyboard
//! handler has to check, and nothing can get out of step with the popup.

/// What the reader asked the popup to do this frame.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Action {
    Nothing,
    /// Move the highlight up or down.
    Step(isize),
    /// Take the highlighted candidate.
    Accept,
    /// Leave the list as it is.
    Close,
}

/// Take the popup's keys out of this frame. Only events with no modifier are taken: Ctrl+Up is
/// still scrolling, and Ctrl+Enter still belongs to the editor.
pub(crate) fn take_keys(ui: &egui::Ui) -> Action {
    let mut action = Action::Nothing;
    ui.ctx().input_mut(|input| {
        input.events.retain(|event| {
            let egui::Event::Key { key, pressed: true, modifiers, .. } = event else {
                return true;
            };
            if modifiers.ctrl || modifiers.command || modifiers.alt {
                return true;
            }
            match key {
                egui::Key::ArrowUp => {
                    if action == Action::Nothing {
                        action = Action::Step(-1);
                    }
                    false
                }
                egui::Key::ArrowDown => {
                    if action == Action::Nothing {
                        action = Action::Step(1);
                    }
                    false
                }
                egui::Key::Enter | egui::Key::Tab => {
                    if action == Action::Nothing {
                        action = Action::Accept;
                    }
                    false
                }
                egui::Key::Escape => {
                    if action == Action::Nothing {
                        action = Action::Close;
                    }
                    false
                }
                _ => true,
            }
        });
    });
    action
}

/// Whether the reader asked for the list even though nothing is being typed.
pub(crate) fn asked(
    ui: &egui::Ui, session: Option<&mut crate::configure::plain::session::PlainSession>,
) -> bool {
    // `Ctrl-Space` anywhere, and hx's `Ctrl-x` in insert mode: that chord asks a language server,
    // and this port's answer to it is the list of words the file already uses.
    ui.input(|input| input.key_pressed(egui::Key::Space) && input.modifiers.ctrl)
        || session.is_some_and(super::helix_insert_keys::take_completion)
}
