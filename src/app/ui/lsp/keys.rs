//! Keyboard meaning for an open language-services popup.

use crate::App;
use crate::app::ui::keyboard::KeyTarget;
use crate::configure::input::InputEvent;
use crate::configure::input_facts::InputFacts;
use crate::lsp::{Popup, PopupKind};

/// Whether a language shortcut belongs to the document this frame.
///
/// The plain editor holds egui focus while the reader types, so `egui_wants_keyboard_input` is
/// always true over text and cannot be the gate here. Only another window layer or a real egui
/// text field — find, quick open, settings, a table cell — owns the keys.
pub(crate) fn shortcuts_allowed(app: &App, input: &InputFacts<'_>) -> bool {
    matches!(KeyTarget::current(app), KeyTarget::Document)
        && !input.text_edit_focused()
        && app.editable()
}

/// Whether Helix insert mode sent its Ctrl-x completion chord as a cut event.
pub(super) fn helix_insert_completion_chord(
    input: &InputFacts<'_>, session: &crate::configure::plain::session::PlainSession,
) -> bool {
    crate::configure::plain::keys::helix_run::enabled(session)
        && crate::configure::plain::keys::helix_run::current_mode(session)
            == crate::configure::plain::keys::helix::Mode::Insert
        && input.has_cut()
}

fn input_event(event: &InputEvent) -> bool {
    matches!(
        event,
        InputEvent::Key { pressed: true, .. }
            | InputEvent::Text(_)
            | InputEvent::Paste(_)
            | InputEvent::Cut
    )
}

/// Any keyboard event closes a hover card the pointer has not entered; copying arrives as
/// `Event::Copy` without a key press of its own.
fn hover_dismisses(event: &InputEvent) -> bool {
    input_event(event) || matches!(event, InputEvent::Copy)
}

enum CompletionEdit {
    Type(String),
    Erase,
}

fn completion_edit(event: &InputEvent) -> Option<CompletionEdit> {
    match event {
        InputEvent::Text(text)
            if !text.is_empty() && text.chars().all(|ch| ch.is_alphanumeric() || ch == '_') =>
        {
            Some(CompletionEdit::Type(text.clone()))
        }
        InputEvent::Key {
            key: crate::configure::input::Key::Backspace,
            pressed: true,
            modifiers,
        } if modifiers.is_none() => Some(CompletionEdit::Erase),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PopupOutcome {
    Swallow,
    PassThrough,
    Activate(usize),
}

/// Decide what a key or text event means for the open popup without touching the document.
pub(crate) fn popup_action(
    popup: &mut Option<Popup>, input: &InputFacts<'_>, hover_card: Option<egui::Rect>,
) -> PopupOutcome {
    let hover = matches!(popup.as_ref().map(|p| &p.kind), Some(PopupKind::Hover));
    if hover {
        let pointer = crate::lsp::hover::HoverPointer {
            at: input.pointer_hover().map(Into::into),
            press_origin: input.pointer_press_origin().map(Into::into),
        };
        if pointer.holds(hover_card) {
            // The reader is working inside the card (resting on it, clicking, or dragging a
            // selection that began on it): keys belong to the card and never dismiss it or edit
            // the document behind. Copy stays available to the card's own label selection.
            input.swallow_editing();
            return PopupOutcome::Swallow;
        }
        if input.pressed(egui::Key::Escape) {
            *popup = None;
            input.swallow_editing();
            return PopupOutcome::Swallow;
        }
        if input.any_event(hover_dismisses) {
            *popup = None;
            return PopupOutcome::PassThrough;
        }
        return PopupOutcome::Swallow;
    }
    if input.pressed(egui::Key::Escape) {
        *popup = None;
        input.swallow_editing();
        return PopupOutcome::Swallow;
    }
    let Some(list) = popup.as_mut() else { return PopupOutcome::Swallow };
    let pressed = |key| input.pressed(key);
    let len = list.items.len().max(1);
    let down = pressed(egui::Key::ArrowDown);
    let up = pressed(egui::Key::ArrowUp);
    let page_down = pressed(egui::Key::PageDown);
    let page_up = pressed(egui::Key::PageUp);
    if down {
        list.selected = (list.selected + 1) % len;
    }
    if up {
        list.selected = (list.selected + len - 1) % len;
    }
    if page_down {
        list.selected = (list.selected + 10).min(len - 1);
    }
    if page_up {
        list.selected = list.selected.saturating_sub(10);
    }
    if down || up || page_down || page_up {
        input.swallow_editing();
        return PopupOutcome::Swallow;
    }
    let chosen = list.selected;
    if pressed(egui::Key::Enter) || pressed(egui::Key::Tab) {
        input.swallow_editing();
        return PopupOutcome::Activate(chosen);
    }
    if matches!(list.kind, PopupKind::Completion) {
        // Typing narrows the list without stealing the character from the editor. Erasing
        // widens it again until the prefix is gone, when the list has no reason to stay open.
        let edits: Vec<_> = input.events().iter().filter_map(completion_edit).collect();
        if !edits.is_empty() {
            for edit in edits {
                let kept = match edit {
                    CompletionEdit::Type(text) => list.type_completion(&text),
                    CompletionEdit::Erase => list.erase_completion(),
                };
                if !kept {
                    *popup = None;
                    break;
                }
            }
            return PopupOutcome::PassThrough;
        }
    }
    // Any other key or text dismisses the list and still reaches the editor in the same frame.
    if input.any_event(input_event) {
        *popup = None;
        return PopupOutcome::PassThrough;
    }
    PopupOutcome::Swallow
}
