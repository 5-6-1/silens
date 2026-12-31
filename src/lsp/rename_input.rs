//! Keyboard handling for a live rename: text, Backspace, Delete, Enter and Escape.

use super::{LspSession, RenameSession};
use super::{cancel, cancel_waiting, confirm, quiet_complete};
use crate::App;
use crate::app::doc::multi;
use egui::{Context, Event, ImeEvent, Key};

/// Put the caret and selection back where the reader left them before the live rename.
pub(super) fn restore(app: &mut App, active: usize, session: &RenameSession) {
    if let Some(doc) = app.state.get_mut(active).and_then(|state| state.edit.editor.as_mut()) {
        doc.move_caret(session.saved_caret.min(doc.len()), false);
        if let Some((from, to)) = session.saved_selection {
            doc.move_caret(from.min(doc.len()), false);
            doc.move_caret(to.min(doc.len()), true);
        }
    }
}

fn swallow(ctx: &Context) {
    ctx.input_mut(|input| {
        input.events.retain(|event| {
            !matches!(
                event,
                Event::Key { .. } | Event::Text(_) | Event::Paste(_) | Event::Cut | Event::Ime(_)
            )
        });
    });
}

/// Keys while a rename is live. Returns true when this layer owns the keyboard this frame.
pub(crate) fn handle_keys(app: &mut App, lsp: &mut LspSession, ctx: &Context) -> bool {
    if lsp.rename.is_none() {
        return false;
    }
    // Rename owns typing until Enter or Escape. The ordinary word list must stay out of the way
    // between keystrokes, including after an undo restores a name that looks like a prefix.
    quiet_complete(app, app.active);
    let Some(session) = lsp.rename.as_ref() else { return false };
    if session.waiting() {
        let escape = ctx.input(|i| i.key_pressed(Key::Escape));
        let typed = ctx.input(|i| {
            i.events.iter().any(|event| {
                matches!(event, Event::Text(_) | Event::Paste(_) | Event::Ime(ImeEvent::Commit(_)))
            })
        });
        if escape {
            swallow(ctx);
            cancel_waiting(app, lsp);
            return true;
        }
        if typed {
            // Let ordinary typing cancel a slow request and immediately edit the document.
            cancel_waiting(app, lsp);
            return false;
        }
        return true;
    }
    if ctx.input(|i| i.pointer.any_pressed()) {
        cancel(app, lsp, ctx);
        return false;
    }
    let Actions { ops, cancel: escape, confirm: enter } = ctx.input(|i| actions(&i.events));
    swallow(ctx);
    if escape {
        cancel(app, lsp, ctx);
        return true;
    }
    if enter {
        confirm(app, lsp, ctx);
        return true;
    }
    if ops.is_empty() {
        return true;
    }
    let active = app.active;
    let mut edited = false;
    for op in ops {
        let Some(session) = lsp.rename.as_mut() else { break };
        if !session.live {
            break;
        }
        let Some(doc) = app.state.get_mut(active).and_then(|state| state.edit.editor.as_mut())
        else {
            break;
        };
        match op {
            Op::Insert(text) => {
                if multi::type_text_all(doc, &text) {
                    session.typed.push_str(&text);
                    session.changed = true;
                    edited = true;
                }
            }
            Op::Backspace => {
                if !session.typed.is_empty() {
                    session.typed.pop();
                    if multi::backspace_all(doc) {
                        session.changed = true;
                        edited = true;
                    }
                } else if multi::backspace_all(doc) {
                    session.changed = true;
                    edited = true;
                }
            }
            Op::Delete => {
                // Once new characters exist, Delete must not eat the source following the name.
                if session.typed.is_empty() && multi::delete_all(doc) {
                    session.changed = true;
                    edited = true;
                }
            }
        }
    }
    if edited {
        app.note_edit_changed(active);
        ctx.request_repaint();
    }
    true
}

fn actions(events: &[Event]) -> Actions {
    let mut result = Actions::default();
    for event in events {
        match event {
            Event::Text(text) | Event::Paste(text) | Event::Ime(ImeEvent::Commit(text)) => {
                let clean = sanitize(text);
                if !clean.is_empty() {
                    result.ops.push(Op::Insert(clean));
                }
            }
            Event::Key { key, pressed: true, modifiers, .. } => match key {
                Key::Escape => result.cancel = true,
                Key::Enter if !modifiers.command && !modifiers.alt => result.confirm = true,
                Key::Backspace => result.ops.push(Op::Backspace),
                Key::Delete => result.ops.push(Op::Delete),
                _ => {}
            },
            _ => {}
        }
    }
    result
}

#[derive(Default)]
struct Actions {
    ops: Vec<Op>,
    cancel: bool,
    confirm: bool,
}

#[derive(Debug, PartialEq, Eq)]
enum Op {
    Insert(String),
    Backspace,
    Delete,
}

fn sanitize(text: &str) -> String {
    text.chars().filter(|ch| !ch.is_control()).collect()
}

#[cfg(test)]
#[path = "rename_input_tests.rs"]
mod tests;
