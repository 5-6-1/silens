//! Keyboard meaning for an open language-services popup.

use crate::App;
use crate::app::ui::keyboard::KeyTarget;
use crate::lsp::{Popup, PopupKind};

/// Whether a language shortcut belongs to the document this frame.
///
/// The plain editor holds egui focus while the reader types, so `egui_wants_keyboard_input` is
/// always true over text and cannot be the gate here. Only another window layer or a real egui
/// text field — find, quick open, settings, a table cell — owns the keys.
pub(crate) fn shortcuts_allowed(app: &App, ctx: &egui::Context) -> bool {
    matches!(KeyTarget::current(app), KeyTarget::Document)
        && !ctx.text_edit_focused()
        && app.editable()
}

/// Whether Helix insert mode sent its Ctrl-x completion chord as a cut event.
pub(super) fn helix_insert_completion_chord(
    ctx: &egui::Context, session: &crate::configure::plain::session::PlainSession,
) -> bool {
    crate::configure::plain::keys::helix_run::enabled(session)
        && crate::configure::plain::keys::helix_run::current_mode(session)
            == crate::configure::plain::keys::helix::Mode::Insert
        && ctx.input(|i| i.events.iter().any(|event| matches!(event, egui::Event::Cut)))
}

fn input_event(event: &egui::Event) -> bool {
    matches!(
        event,
        egui::Event::Key { pressed: true, .. }
            | egui::Event::Text(_)
            | egui::Event::Paste(_)
            | egui::Event::Cut
    )
}

enum CompletionEdit {
    Type(String),
    Erase,
}

fn completion_edit(event: &egui::Event) -> Option<CompletionEdit> {
    match event {
        egui::Event::Text(text)
            if !text.is_empty() && text.chars().all(|ch| ch.is_alphanumeric() || ch == '_') =>
        {
            Some(CompletionEdit::Type(text.clone()))
        }
        egui::Event::Key { key: egui::Key::Backspace, pressed: true, modifiers, .. }
            if modifiers.is_none() =>
        {
            Some(CompletionEdit::Erase)
        }
        _ => None,
    }
}

/// Keys the popup already interpreted must not be seen again by the editor beneath it.
pub(super) fn swallow_keys(ctx: &egui::Context) {
    ctx.input_mut(|input| {
        input.events.retain(|event| {
            !matches!(
                event,
                egui::Event::Key { .. }
                    | egui::Event::Text(_)
                    | egui::Event::Paste(_)
                    | egui::Event::Cut
            )
        });
    });
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::lsp) enum PopupOutcome {
    Swallow,
    PassThrough,
    Activate(usize),
}

/// Decide what a key or text event means for the open popup without touching the document.
pub(in crate::lsp) fn popup_action(popup: &mut Option<Popup>, ctx: &egui::Context) -> PopupOutcome {
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        *popup = None;
        swallow_keys(ctx);
        return PopupOutcome::Swallow;
    }
    let hover = matches!(popup.as_ref().map(|p| &p.kind), Some(PopupKind::Hover));
    if hover {
        if ctx.input(|i| i.events.iter().any(input_event)) {
            *popup = None;
            return PopupOutcome::PassThrough;
        }
        return PopupOutcome::Swallow;
    }
    let Some(list) = popup.as_mut() else { return PopupOutcome::Swallow };
    let pressed = |key| ctx.input(|i| i.key_pressed(key));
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
        swallow_keys(ctx);
        return PopupOutcome::Swallow;
    }
    let chosen = list.selected;
    if pressed(egui::Key::Enter) || pressed(egui::Key::Tab) {
        swallow_keys(ctx);
        return PopupOutcome::Activate(chosen);
    }
    if matches!(list.kind, PopupKind::Completion) {
        // Typing narrows the list without stealing the character from the editor. Erasing
        // widens it again until the prefix is gone, when the list has no reason to stay open.
        let edits: Vec<_> = ctx.input(|i| i.events.iter().filter_map(completion_edit).collect());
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
    if ctx.input(|i| i.events.iter().any(input_event)) {
        *popup = None;
        return PopupOutcome::PassThrough;
    }
    PopupOutcome::Swallow
}
