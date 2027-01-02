//! Keyboard, pointer, and IME handling for an active placeholder session.

use super::LspSession;
use super::rename::quiet_complete;
use super::snippet::finish;
use crate::App;
use crate::app::shell_port::ShellPort;
use crate::configure::input::{InputEvent, Key};
use crate::configure::input_facts::InputFacts;

enum Op {
    Insert(String),
    Backspace,
    Delete,
    Tab { backward: bool },
}

/// Keep a placeholder selected until typing replaces it; pass ordinary commands on after ending.
pub(crate) fn handle_keys(
    app: &mut App, lsp: &mut LspSession, shell: &dyn ShellPort, input: &InputFacts<'_>,
) -> bool {
    let active = app.active;
    let path = app.file_path_of(active);
    let switched =
        lsp.snippet.as_ref().is_some_and(|session| path.as_deref() != Some(session.path()));
    if switched && let Some(session) = lsp.snippet.take() {
        let index = (0..app.state.len())
            .find(|&index| app.file_path_of(index).as_deref() == Some(session.path()));
        if let Some(index) = index
            && let Some(doc) = app.state.get_mut(index).and_then(|state| state.edit.editor.as_mut())
            && session.owns_undo()
        {
            doc.end_session();
        }
    }
    if lsp.snippet.is_none() {
        return false;
    }
    quiet_complete(app, active);
    if input.pointer_pressed() {
        finish(app, lsp);
        return false;
    }
    let mut ops = Vec::new();
    let mut escape = false;
    let mut pass_through = false;
    for event in input.events().iter() {
        match event {
            InputEvent::Text(text) => {
                let clean = sanitize(text);
                if !clean.is_empty() {
                    ops.push(Op::Insert(clean));
                }
            }
            InputEvent::Paste(text) | InputEvent::ImeCommit(text) => {
                let clean = sanitize(text);
                if !clean.is_empty() {
                    ops.push(Op::Insert(clean));
                }
            }
            InputEvent::Key { pressed: true, modifiers, .. }
                if modifiers.command || modifiers.alt =>
            {
                pass_through = true;
            }
            InputEvent::Key { key, pressed: true, modifiers } => match key {
                Key::Escape => escape = true,
                Key::Tab => ops.push(Op::Tab { backward: modifiers.shift }),
                Key::Backspace => ops.push(Op::Backspace),
                Key::Delete => ops.push(Op::Delete),
                // Printable keys also arrive as Text, which is the event that edits the field.
                Key::Enter
                | Key::Insert
                | Key::Home
                | Key::End
                | Key::PageUp
                | Key::PageDown
                | Key::ArrowLeft
                | Key::ArrowRight
                | Key::ArrowUp
                | Key::ArrowDown
                | Key::F1
                | Key::F2
                | Key::F3
                | Key::F4
                | Key::F5
                | Key::F6
                | Key::F7
                | Key::F8
                | Key::F9
                | Key::F10
                | Key::F11
                | Key::F12
                | Key::F13
                | Key::F14
                | Key::F15
                | Key::F16
                | Key::F17
                | Key::F18
                | Key::F19
                | Key::F20
                | Key::F21
                | Key::F22
                | Key::F23
                | Key::F24
                | Key::F25
                | Key::F26
                | Key::F27
                | Key::F28
                | Key::F29
                | Key::F30
                | Key::F31
                | Key::F32
                | Key::F33
                | Key::F34
                | Key::F35 => pass_through = true,
                _ => {}
            },
            InputEvent::Cut | InputEvent::Copy => pass_through = true,
            _ => {}
        }
    }
    if pass_through {
        finish(app, lsp);
        return false;
    }
    input.swallow_snippet();
    if escape {
        finish(app, lsp);
        return true;
    }
    let mut edited = false;
    let mut finished = false;
    for op in ops {
        let Some(session) = lsp.snippet.as_mut() else { break };
        let Some(doc) = app.state.get_mut(active).and_then(|state| state.edit.editor.as_mut())
        else {
            lsp.snippet = None;
            break;
        };
        match op {
            Op::Insert(text) => edited |= session.type_text(doc, &text),
            Op::Backspace => edited |= session.backspace(doc),
            Op::Delete => edited |= session.delete(doc),
            Op::Tab { backward } => {
                if session.tab(doc, backward) {
                    finished = true;
                }
            }
        }
    }
    if finished {
        finish(app, lsp);
    }
    if edited {
        app.note_edit_changed(active);
        shell.request_repaint();
    }
    true
}

fn sanitize(text: &str) -> String {
    text.chars().filter(|ch| !ch.is_control()).collect()
}
