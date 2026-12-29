//! Macros: `Q` records the keys that follow into a register, `q` plays that register back.
//!
//! hx 25.07.1 binds `"Q" => record_macro` and `"q" => replay_macro`
//! (`helix-term/src/keymap/default.rs:158-159`). Neither key asks for a name of its own: the
//! register comes from the `"` prefix, so `"bQ` records into `b` while a bare `Q` records into
//! the unnamed `@` — `let reg = cx.register.take().unwrap_or('@');` in `record_macro`, and the
//! same `unwrap_or('@')` in `replay_macro`. The recording is stored AS TEXT in that register
//! (`cx.editor.registers.write(reg, vec![s])`), with named keys written as `<Esc>`, and a replay
//! parses the register's text back into keys.
//!
//! This port records the keys the translator would see: text characters and `Escape`, which is
//! what ends an insert and therefore has to survive into the replay — without it the replay stays
//! in insert mode and the next line's text runs into the line above. Chords pressed during a
//! recording are not written down.

use super::doc::Doc;
use super::helix::{Helix, Key, Mode, Range};
use super::helix_register::Registers;
use super::helix_run::set_message;
use crate::app::doc::TextEdit;

/// How a named key is written into a register, hx's `<Esc>` spelling.
const ESCAPE: &str = "<Esc>";

fn state_id() -> egui::Id {
    egui::Id::unique("silens/helix-macros")
}

/// What is being recorded right now, and which registers are replaying.
#[derive(Clone, Default)]
pub(crate) struct Macros {
    recording: Option<char>,
    keys: Vec<Key>,
    replaying: Vec<char>,
}

fn read(ctx: &egui::Context) -> Macros {
    ctx.data(|data| data.get_temp::<Macros>(state_id()).unwrap_or_default())
}

fn write(ctx: &egui::Context, macros: Macros) {
    ctx.data_mut(|data| data.insert_temp(state_id(), macros));
}

/// The text a recording turns into: characters as themselves, `Escape` as `<Esc>`.
fn text_of(keys: &[Key]) -> String {
    let mut out = String::new();
    for &key in keys {
        match key {
            Key::Char(ch) => out.push(ch),
            Key::Escape => out.push_str(ESCAPE),
        }
    }
    out
}

/// The keys a register's text spells out again — the inverse of `text_of`.
fn keys_of(text: &str) -> Vec<Key> {
    let mut keys = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        if let Some(tail) = rest.strip_prefix(ESCAPE) {
            keys.push(Key::Escape);
            rest = tail;
            continue;
        }
        let ch = rest.chars().next().unwrap_or_default();
        keys.push(Key::Char(ch));
        rest = &rest[ch.len_utf8()..];
    }
    keys
}

/// What the prompt row should say while a recording runs — hx's `REC` marker.
pub(crate) fn pending(ctx: &egui::Context) -> Option<String> {
    read(ctx).recording.map(|name| format!("recording @{name}"))
}

/// Play a recording back through the translator; `feed` then `apply` is the path a typed key
/// takes, so the replay moves the selections exactly as typing the keys would.
fn replay(doc: &mut Doc, helix: &mut Helix, keys: &[Key]) {
    for &key in keys {
        // Typing is not a step: in insert mode a character goes straight into the buffer, which is
        // what a recorded `c …` has to reproduce.
        if helix.mode == Mode::Insert
            && let Key::Char(ch) = key
        {
            let at = helix.range.to();
            let mut buf = [0u8; 4];
            let _ = doc.commit_current(&[TextEdit::new(at, at, ch.encode_utf8(&mut buf))]);
            helix.range = Range::point(at + ch.len_utf8());
            continue;
        }
        if let Some(step) = helix.feed(key) {
            super::helix_multi::apply(doc, step, helix, &[]);
        }
    }
}

/// Record the `Escape` that ends an insert, which is the only non-character key a macro keeps.
pub(crate) fn record_escape(ctx: &egui::Context) {
    let mut macros = read(ctx);
    if macros.recording.is_some() {
        macros.keys.push(Key::Escape);
        write(ctx, macros);
    }
}

/// Record text typed in insert mode. It does not pass through the translator — `viewer_input`
/// hands it straight to the buffer — so the recording picks it up here.
pub(crate) fn record_text(ctx: &egui::Context, text: &str) {
    let mut macros = read(ctx);
    if macros.recording.is_some() {
        macros.keys.extend(text.chars().map(Key::Char));
        write(ctx, macros);
    }
}

/// Stop the recording and write it into its register, hx's `record_macro` second press.
fn stop(ctx: &egui::Context, macros: &mut Macros, registers: &mut Registers, name: char) {
    let keys = std::mem::take(&mut macros.keys);
    macros.recording = None;
    match registers.write(name, text_of(&keys)) {
        Ok(()) => set_message(ctx, format!("Recorded to register [{name}]")),
        Err(error) => set_message(ctx, error),
    }
}

/// Start a recording (or stop the running one), hx's `record_macro`.
fn toggle(
    ctx: &egui::Context, macros: &mut Macros, registers: &mut Registers, picked: Option<char>,
) {
    match macros.recording {
        Some(name) => stop(ctx, macros, registers, name),
        None => {
            let name = picked.unwrap_or('@');
            macros.recording = Some(name);
            macros.keys.clear();
            set_message(ctx, format!("Recording to register [{name}]"));
        }
    }
}

/// Play a register's text back, hx's `replay_macro`.
fn play(
    ctx: &egui::Context, macros: &mut Macros, registers: &Registers, doc: &mut Doc,
    helix: &mut Helix, name: char,
) {
    if macros.replaying.contains(&name) {
        set_message(
            ctx,
            format!("Cannot replay from register [{name}] because already replaying from it"),
        );
        return;
    }
    let Some(text) = registers.read(name, doc, helix) else {
        set_message(ctx, format!("Register [{name}] empty"));
        return;
    };
    let keys = keys_of(&text);
    macros.replaying.push(name);
    replay(doc, helix, &keys);
    macros.replaying.pop();
}

/// Take one typed character. Returns `true` when the macro layer consumed it.
///
/// `picked` is the register `"` chose for this command, which `helix_run` has already taken off
/// the register state by the time a character is looked at.
pub(crate) fn consume(
    ctx: &egui::Context, doc: &mut Doc, helix: &mut Helix, registers: &mut Registers, ch: char,
    picked: Option<char>,
) -> bool {
    let mut macros = read(ctx);
    let consumed = if let Some(name) = macros.recording {
        match ch {
            // `Q` is hx's toggle: it ends the recording and writes what came before it.
            'Q' => {
                stop(ctx, &mut macros, registers, name);
                true
            }
            // A replay started from inside a recording is not written into it.
            'q' => {
                let name = picked.unwrap_or('@');
                play(ctx, &mut macros, registers, doc, helix, name);
                true
            }
            // A recorded key is also run, exactly as hx runs the keys it records.
            _ => {
                macros.keys.push(Key::Char(ch));
                write(ctx, macros);
                return false;
            }
        }
    } else {
        match ch {
            'Q' => {
                toggle(ctx, &mut macros, registers, picked);
                true
            }
            'q' => {
                let name = picked.unwrap_or('@');
                play(ctx, &mut macros, registers, doc, helix, name);
                true
            }
            _ => false,
        }
    };
    write(ctx, macros);
    consumed
}

#[cfg(test)]
#[path = "helix_macro_tests.rs"]
mod tests;
