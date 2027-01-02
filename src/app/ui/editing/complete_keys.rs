//! The keys a popup owns while it is open.
//!
//! They are removed from the frame's event list before the editor sees them, because the editor
//! would otherwise take Up/Down as caret movement and Enter as a newline while the reader is
//! picking a candidate. Removing the event is the whole mechanism: there is no flag the keyboard
//! handler has to check, and nothing can get out of step with the popup.

use crate::configure::input_facts::InputFacts;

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
    let facts = InputFacts::capture(ui.ctx());
    let mut action = Action::Nothing;
    {
        let events = facts.events();
        for event in events.iter() {
            let next = popup_action(event);
            if next != Action::Nothing && action == Action::Nothing {
                action = next;
            }
        }
    }
    facts.retain(|event| popup_action(event) == Action::Nothing);
    action
}

/// What a popup key asks for, if the event is one.
fn popup_action(event: &crate::configure::input::InputEvent) -> Action {
    let crate::configure::input::InputEvent::Key { key, pressed: true, modifiers } = event else {
        return Action::Nothing;
    };
    if modifiers.ctrl || modifiers.command || modifiers.alt {
        return Action::Nothing;
    }
    use crate::configure::input::Key;
    match key {
        Key::ArrowUp => Action::Step(-1),
        Key::ArrowDown => Action::Step(1),
        Key::Enter | Key::Tab => Action::Accept,
        Key::Escape => Action::Close,
        _ => Action::Nothing,
    }
}

/// Whether the reader asked for the list even though nothing is being typed.
pub(crate) fn asked(
    ui: &egui::Ui, session: Option<&mut crate::configure::plain::session::PlainSession>,
) -> bool {
    // `Ctrl-Space` anywhere, and hx's `Ctrl-x` in insert mode: that chord asks a language server,
    // and this port's answer to it is the list of words the file already uses.
    let facts = InputFacts::capture(ui.ctx());
    (facts.pressed(egui::Key::Space) && facts.modifiers().ctrl)
        || session.is_some_and(super::helix_insert_keys::take_completion)
}
