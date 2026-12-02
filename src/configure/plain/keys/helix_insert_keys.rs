//! hx's `[insert]` table: the keys in insert mode that are not characters.
//!
//! Insert mode here is the plain editor's keys plus `esc`, but where hx binds something of its own
//! the hx binding wins — `Ctrl-w` deletes the word before the cursor instead of closing the
//! window, `Ctrl-d` deletes a character instead of paging. The table being ported is
//! `helix-term/src/keymap/default.rs`'s `let insert = keymap!` block; what this port still does
//! not have is listed in `docs/helix-parity.md`.
//!
//! Every edit goes through `helix_insert::at_every_selection`, so it happens at each selection,
//! which is what hx does with `delete_by_selection_insert_mode`.

use super::doc::Doc;
use super::helix::Range;
use super::helix_word::{WordMotionTarget, word_move};
use egui::{Context, Key, Modifiers};

/// Whether one of hx's insert-mode chords is on this key.
///
/// The classic table asks this before it acts, so an insert-mode chord cannot also fire a window
/// shortcut. `Ctrl-s` is left out on purpose: hx's checkpoint on it still runs, and the save runs
/// too (`helix_owns` says why).
pub(crate) fn owns(key: Key, modifiers: Modifiers) -> bool {
    let ctrl = modifiers.ctrl || modifiers.command;
    match key {
        Key::W | Key::U | Key::K | Key::H | Key::D | Key::J | Key::R | Key::X if ctrl => true,
        Key::Backspace => modifiers.alt || modifiers.shift,
        Key::Delete => modifiers.alt,
        _ => false,
    }
}

/// Handle one of hx's insert-mode keys, and say whether it was one.
pub(crate) fn chord(
    ctx: &Context, doc: &mut Doc, key: Key, modifiers: Modifiers, indent: Option<&str>,
) -> bool {
    // On Windows a Ctrl chord carries both flags (egui-winit maps `command` to ctrl), so either
    // spelling means the chord.
    let ctrl = modifiers.ctrl || modifiers.command;
    match key {
        // `Ctrl-w` / `Alt-backspace`: delete the word before the cursor.
        Key::W if ctrl => word_backward(ctx, doc),
        Key::Backspace if modifiers.alt => word_backward(ctx, doc),
        // `Alt-d` / `Alt-delete`: delete the word after it.
        Key::D if modifiers.alt => word_forward(ctx, doc),
        Key::Delete if modifiers.alt => word_forward(ctx, doc),
        // `Ctrl-u`: kill back to the first non-blank, or to the line start when already there.
        Key::U if ctrl => kill_to_line_start(ctx, doc),
        // `Ctrl-k`: kill forward to the line end, or take the break when already on it.
        Key::K if ctrl => kill_to_line_end(ctx, doc),
        // `Ctrl-h` / `Shift-backspace`: one character back (`backspace` in hx's table).
        Key::H if ctrl => char_backward(ctx, doc),
        Key::Backspace if modifiers.shift => char_backward(ctx, doc),
        // `Ctrl-d`: one character forward (`del` in hx's table).
        Key::D if ctrl => char_forward(ctx, doc),
        // `Ctrl-j`: a newline, exactly what `ret` does.
        Key::J if ctrl => newline(ctx, doc, indent),
        // `Ctrl-r`: the next character names a register, whose text is typed instead.
        Key::R if ctrl => {
            want_register(ctx);
            true
        }
        // `Ctrl-x`: hx asks a language server. This port has none, so the nearest honest answer
        // is its own list of the words the file already uses (`super::complete`).
        Key::X if ctrl => {
            want_completion(ctx);
            true
        }
        // `Ctrl-s`: close the undo group, so the next `u` stops here instead of at `esc`.
        Key::S if ctrl => checkpoint(doc),
        // `tab` and `Shift-tab` are both `insert_tab` in hx's table (a `tab` runs `smart_tab`,
        // whose default mode ends in `insert_tab`): the indent unit, typed at every cursor.
        Key::Tab => super::helix_insert::unit(ctx, doc, indent),
        _ => false,
    }
}

/// `delete_word_backward`: the word before the cursor goes.
fn word_backward(ctx: &Context, doc: &mut Doc) -> bool {
    super::helix_insert::at_every_selection(ctx, doc, &mut |doc, at| {
        let at = at.min(doc.len());
        let moved = word_move(doc, Range::point(at), 1, WordMotionTarget::PrevWordStart);
        let mut start = moved.from();
        // hx's `exclude_cursor`: when the motion does not travel (the cursor already starts a
        // word) one character goes instead — except at the very end of the file. Measured, not
        // guessed: `one two\n` at the line end deletes `two`, at column 4 (the start of `two`)
        // deletes `one `, and at the document start nothing moves.
        if start == at && at != doc.len() {
            start = doc.prev_char(at);
        }
        if start >= at {
            return Some((at, 0));
        }
        doc.replace_range(start, at, "");
        Some((start, 0))
    })
}

/// `delete_word_forward`: the word after the cursor goes.
fn word_forward(ctx: &Context, doc: &mut Doc) -> bool {
    super::helix_insert::at_every_selection(ctx, doc, &mut |doc, at| {
        let at = at.min(doc.len());
        let end = word_move(doc, Range::point(at), 1, WordMotionTarget::NextWordEnd).to();
        if end <= at {
            return Some((at, 0));
        }
        doc.replace_range(at, end, "");
        Some((at, 0))
    })
}

/// `kill_to_line_start`, following hx branch by branch.
fn kill_to_line_start(ctx: &Context, doc: &mut Doc) -> bool {
    super::helix_insert::at_every_selection(ctx, doc, &mut |doc, at| {
        let at = at.min(doc.len());
        let (line, _) = doc.line_col(at);
        let first = doc.index_of(line, 0);
        let head = if at == first && line != 0 {
            // On the line start: take the break that ends the line above.
            let above = doc.line_text(line - 1).chars().count();
            doc.index_of(line - 1, above)
        } else if let Some(blank) = doc.line_text(line).chars().position(|ch| !ch.is_whitespace()) {
            // Back to the first non-blank when the cursor is past it, to the start otherwise.
            let stop = doc.index_of(line, blank);
            if stop < at { stop } else { first }
        } else {
            first
        };
        if head >= at {
            return Some((at, 0));
        }
        doc.replace_range(head, at, "");
        Some((head, 0))
    })
}

/// `kill_to_line_end`: forward to the line end, and the break itself when already there.
fn kill_to_line_end(ctx: &Context, doc: &mut Doc) -> bool {
    super::helix_insert::at_every_selection(ctx, doc, &mut |doc, at| {
        let at = at.min(doc.len());
        let (line, _) = doc.line_col(at);
        let width = doc.line_text(line).chars().count();
        let eol = doc.index_of(line, width);
        let end =
            if at == eol && line + 1 < doc.line_count() { doc.index_of(line + 1, 0) } else { eol };
        if end <= at {
            return Some((at, 0));
        }
        doc.replace_range(at, end, "");
        Some((at, 0))
    })
}

fn char_backward(ctx: &Context, doc: &mut Doc) -> bool {
    super::helix_insert::at_every_selection(ctx, doc, &mut |doc, at| {
        let at = at.min(doc.len());
        let start = doc.prev_char(at);
        if start >= at {
            return Some((at, 0));
        }
        doc.replace_range(start, at, "");
        Some((start, 0))
    })
}

fn char_forward(ctx: &Context, doc: &mut Doc) -> bool {
    super::helix_insert::at_every_selection(ctx, doc, &mut |doc, at| {
        let at = at.min(doc.len());
        let end = doc.next_char(at);
        if end <= at {
            return Some((at, 0));
        }
        doc.replace_range(at, end, "");
        Some((at, 0))
    })
}

fn newline(ctx: &Context, doc: &mut Doc, indent: Option<&str>) -> bool {
    if !super::helix_insert::enter(ctx, doc, indent) {
        super::auto_indent::enter(doc, indent);
    }
    true
}

/// The character after `Ctrl-r` names a register; it has to survive to the next text event.
const REGISTER: &str = "just-open/helix-insert-register";

/// `Ctrl-x` asks for the list on a frame that typed nothing.
const COMPLETION: &str = "just-open/helix-insert-completion";

fn want_register(ctx: &Context) {
    ctx.data_mut(|data| data.insert_temp(egui::Id::unique(REGISTER), true));
}

/// Was `Ctrl-r` pressed since the last character? Clears the flag either way.
pub(crate) fn take_register(ctx: &Context) -> bool {
    ctx.data_mut(|data| data.remove_temp::<bool>(egui::Id::unique(REGISTER)).unwrap_or(false))
}

/// Ask for the completion list on this frame, from a key the chord table did not see.
pub(crate) fn want_completion(ctx: &Context) {
    ctx.data_mut(|data| data.insert_temp(egui::Id::unique(COMPLETION), true));
}

/// Was `Ctrl-x` pressed this frame? Clears the flag either way.
pub(crate) fn take_completion(ctx: &Context) -> bool {
    ctx.data_mut(|data| data.remove_temp::<bool>(egui::Id::unique(COMPLETION)).unwrap_or(false))
}

/// `insert_register`: type what `name` holds at every cursor. hx reads the register and inserts
/// its text; an empty register inserts nothing, and the character that named it is not typed.
pub(crate) fn insert_register(ctx: &Context, doc: &mut Doc, name: char) -> bool {
    let registers = super::helix_register::read_state(ctx);
    let state = ctx.data(|data| {
        data.get_temp::<super::helix::Helix>(super::helix_state::state_id()).unwrap_or_default()
    });
    let text = registers.values(name, doc, &state).join("\n");
    if text.is_empty() {
        // hx's `insert_register` inserts nothing for an empty register, and the naming character
        // is still consumed, not typed.
        return true;
    }
    let _ = super::helix_insert::at_every_selection(ctx, doc, &mut |doc, at| {
        let at = at.min(doc.len());
        doc.replace_range(at, at, &text);
        Some((at, text.len()))
    });
    true
}

/// `commit_undo_checkpoint`: end the open undo group and start a new one, so the next `u` stops
/// here instead of undoing the whole insert session.
fn checkpoint(doc: &mut Doc) -> bool {
    doc.session(false);
    doc.session(true);
    true
}
